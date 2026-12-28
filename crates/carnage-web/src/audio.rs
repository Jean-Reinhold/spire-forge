//! Plays the sounds of `carnage-audio` with the Web Audio API.

use std::collections::{HashMap, VecDeque};

use carnage_audio::{BARS, SAMPLE_RATE, Sfx, Stem, StemRenderer, bar_samples, room};
use carnage_core::content::cards::{Kind, Pile, State};
use carnage_core::content::status::Status;
use carnage_core::fight::{Event, Exit, Harm, Who};
use wasm_bindgen::JsValue;
use web_sys::{
    AudioBuffer, AudioBufferSourceNode, AudioContext, AudioContextState, ConvolverNode, GainNode,
};

use crate::save::Settings;

/// Where the player is, which decides the layers of the music.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Title,
    /// Doors, and rooms where nobody waits.
    House,
    /// Rooms with somebody to talk to.
    Company,
    Fight,
    Dinner,
    Over,
}

/// Loudness of simmer, strings, accordion, pots and dinner.
const fn mix(place: Place) -> [f32; 5] {
    match place {
        Place::Title => [0.80, 0.60, 0.80, 0.0, 0.0],
        Place::House => [0.60, 0.85, 0.0, 0.0, 0.0],
        Place::Company => [0.50, 0.60, 0.70, 0.0, 0.0],
        Place::Fight => [0.40, 0.75, 0.30, 0.85, 0.0],
        Place::Dinner => [0.30, 0.65, 0.55, 0.90, 1.0],
        Place::Over => [0.55, 0.0, 0.0, 0.0, 0.0],
    }
}

/// A sound may not start again before this many seconds.
const fn rest_of(sound: Sfx) -> f64 {
    match sound {
        Sfx::Card => 0.055,
        Sfx::Good | Sfx::Bad | Sfx::Tool | Sfx::Lid => 0.16,
        Sfx::Munch | Sfx::Sizzle | Sfx::Ready | Sfx::Heal => 0.2,
        _ => 0.04,
    }
}

struct Layer {
    buffer: AudioBuffer,
    renderer: StemRenderer,
    bar: usize,
    gain: GainNode,
}

pub struct Speaker {
    context: AudioContext,
    master: GainNode,
    music: GainNode,
    effects: GainNode,
    echo: ConvolverNode,
    sounds: HashMap<Sfx, AudioBuffer>,
    /// Effects that still have to be rendered.
    waiting: VecDeque<Sfx>,
    layers: Vec<Layer>,
    playing: bool,
    last: HashMap<Sfx, f64>,
    place: Place,
    /// Plates that come one after the other climb in pitch.
    ladder: (f64, u32),
}

impl Speaker {
    pub fn new() -> Result<Self, JsValue> {
        let context = AudioContext::new()?;
        let master = context.create_gain()?;
        let limiter = context.create_dynamics_compressor()?;
        limiter.threshold().set_value(-10.0);
        limiter.ratio().set_value(8.0);
        limiter.attack().set_value(0.003);
        limiter.release().set_value(0.18);
        master.connect_with_audio_node(&limiter)?;
        limiter.connect_with_audio_node(&context.destination())?;
        let music = context.create_gain()?;
        let effects = context.create_gain()?;
        music.connect_with_audio_node(&master)?;
        effects.connect_with_audio_node(&master)?;

        // Everything rings a little between the same tiles.
        let echo = context.create_convolver()?;
        let wet = context.create_gain()?;
        wet.gain().set_value(0.16);
        // A convolver only takes a buffer at the rate of its context.
        let rate = context.sample_rate();
        let sides = room().map(|side| resample(&side, rate / SAMPLE_RATE as f32));
        let buffer = context.create_buffer(2, sides[0].len() as u32, rate)?;
        for (channel, samples) in sides.iter().enumerate() {
            buffer.copy_to_channel(samples, channel as i32)?;
        }
        echo.set_buffer(Some(&buffer));
        echo.connect_with_audio_node(&wet)?;
        wet.connect_with_audio_node(&master)?;
        music.connect_with_audio_node(&echo)?;

        let length = (bar_samples() * BARS) as u32;
        let mut layers = Vec::new();
        for stem in Stem::ALL {
            let gain = context.create_gain()?;
            gain.gain().set_value(0.0);
            gain.connect_with_audio_node(&music)?;
            layers.push(Layer {
                buffer: context.create_buffer(1, length, SAMPLE_RATE as f32)?,
                renderer: StemRenderer::new(stem),
                bar: 0,
                gain,
            });
        }
        Ok(Self {
            context,
            master,
            music,
            effects,
            echo,
            sounds: HashMap::new(),
            waiting: Sfx::ALL.iter().copied().collect(),
            layers,
            playing: false,
            last: HashMap::new(),
            place: Place::Title,
            ladder: (0.0, 0),
        })
    }

    /// Browsers start sound only after the player touched the page.
    pub fn wake(&self) {
        if self.context.state() == AudioContextState::Suspended {
            let _ = self.context.resume();
        }
    }

    pub fn sleep(&self) {
        let _ = self.context.suspend();
    }

    pub fn tune(&self, settings: &Settings) {
        let now = self.context.current_time();
        let set = |node: &GainNode, value: f32| {
            let _ = node.gain().set_target_at_time(value, now, 0.03);
        };
        set(&self.master, if settings.muted { 0.0 } else { 0.9 });
        set(&self.music, settings.music * settings.music * 0.8);
        set(&self.effects, settings.effects * settings.effects);
    }

    /// Renders one more piece of sound. Call once a frame until it is done.
    pub fn work(&mut self) -> Result<(), JsValue> {
        if let Some(sound) = self.waiting.pop_front() {
            self.render(sound)?;
            return Ok(());
        }
        if self.playing {
            return Ok(());
        }
        // The layer with the fewest bars is next, so all of them finish together.
        let Some(next) = self.layers.iter_mut().min_by_key(|layer| layer.bar) else {
            return Ok(());
        };
        if let Some(samples) = next.renderer.next_bar() {
            let start = (next.bar * bar_samples()) as u32;
            next.buffer.copy_to_channel_with_start_in_channel(&samples, 0, start)?;
            next.bar += 1;
            return Ok(());
        }
        self.start_music()
    }

    fn render(&mut self, sound: Sfx) -> Result<AudioBuffer, JsValue> {
        let samples = sound.render();
        let buffer = self.context.create_buffer(1, samples.len() as u32, SAMPLE_RATE as f32)?;
        buffer.copy_to_channel(&samples, 0)?;
        self.sounds.insert(sound, buffer.clone());
        Ok(buffer)
    }

    fn start_music(&mut self) -> Result<(), JsValue> {
        self.playing = true;
        let start = self.context.current_time() + 0.1;
        for layer in &self.layers {
            let source = self.source(&layer.buffer)?;
            source.set_loop(true);
            source.connect_with_audio_node(&layer.gain)?;
            source.start_with_when(start)?;
        }
        self.blend(1.2);
        Ok(())
    }

    fn source(&self, buffer: &AudioBuffer) -> Result<AudioBufferSourceNode, JsValue> {
        let source = self.context.create_buffer_source()?;
        source.set_buffer(Some(buffer));
        Ok(source)
    }

    /// Changes the layers of the music. True if the place is new.
    pub fn go(&mut self, place: Place) -> bool {
        let new = self.place != place;
        if new {
            self.place = place;
            self.blend(0.6);
        }
        new
    }

    fn blend(&self, seconds: f64) {
        let now = self.context.current_time();
        for (layer, loudness) in self.layers.iter().zip(mix(self.place)) {
            let _ = layer.gain.gain().set_target_at_time(loudness, now, seconds);
        }
    }

    pub fn play(&mut self, sound: Sfx, volume: f32) {
        self.play_at(sound, volume, 1.0, 0.0);
    }

    /// `pan` runs from -1 on the left to 1 on the right.
    fn play_at(&mut self, sound: Sfx, volume: f32, pitch: f32, pan: f32) {
        let now = self.context.current_time();
        if self.context.state() != AudioContextState::Running
            || self.last.get(&sound).is_some_and(|last| now - last < rest_of(sound))
        {
            return;
        }
        self.last.insert(sound, now);
        // A missing sound is only a missing sound.
        let _ = self.start(sound, volume, pitch, pan);
    }

    fn start(&mut self, sound: Sfx, volume: f32, pitch: f32, pan: f32) -> Result<(), JsValue> {
        let buffer = match self.sounds.get(&sound) {
            Some(buffer) => buffer.clone(),
            None => self.render(sound)?,
        };
        let source = self.source(&buffer)?;
        // The same knife never sounds exactly the same twice. Bells and tunes stay in tune.
        let blow = matches!(
            sound,
            Sfx::Card | Sfx::Chop | Sfx::ChopHard | Sfx::Hurt | Sfx::Slash | Sfx::Step | Sfx::Munch
        );
        let drift = if blow { 0.93 + js_sys::Math::random() as f32 * 0.14 } else { 1.0 };
        source.playback_rate().set_value(pitch * drift);
        let gain = self.context.create_gain()?;
        gain.gain().set_value(volume);
        let panner = self.context.create_stereo_panner()?;
        panner.pan().set_value(pan);
        source.connect_with_audio_node(&gain)?;
        gain.connect_with_audio_node(&panner)?;
        panner.connect_with_audio_node(&self.effects)?;
        if volume >= 0.5 {
            panner.connect_with_audio_node(&self.echo)?;
        }
        source.start()
    }

    /// Plays what happened in one moment at the table.
    pub fn absorb(&mut self, events: &[Event]) {
        for event in events {
            if let Event::Plates(count) = event {
                self.climb(*count);
            } else if let Some((sound, volume, who)) = sound_of(event) {
                let pan = match who {
                    None => 0.0,
                    Some(Who::Cook) => -0.4,
                    Some(Who::Guest(place)) => 0.2 + (place % 4) as f32 * 0.12,
                };
                self.play_at(sound, volume, 1.0, pan);
            }
        }
    }

    fn climb(&mut self, count: i32) {
        // Steps of D minor, the key of the music.
        const STEPS: [f32; 8] = [0.0, 2.0, 3.0, 5.0, 7.0, 8.0, 10.0, 12.0];
        if count <= 0 {
            return;
        }
        let now = self.context.current_time();
        let (last, step) = self.ladder;
        let step = if now - last < 1.2 { step + 1 } else { 0 };
        self.ladder = (now, step);
        let pitch = 2.0_f32.powf(STEPS[step.min(7) as usize] / 12.0);
        self.play_at(Sfx::Plate, 0.5, pitch, -0.3);
    }
}

/// The sound of an event, how loud it is, and who makes it.
fn sound_of(event: &Event) -> Option<(Sfx, f32, Option<Who>)> {
    Some(match event {
        Event::TurnBegins(turn) if *turn > 1 => (Sfx::Turn, 0.45, None),
        Event::Moved { to: Pile::Hand, .. } => (Sfx::Card, 0.42, None),
        // A guest throws a mess into a pile.
        Event::Moved { from: None, .. } => (Sfx::Splat, 0.45, None),
        Event::Shuffled => (Sfx::Shuffle, 0.5, None),
        Event::Played { card, .. } => match card.def().kind {
            Kind::Attack => (Sfx::Slash, 0.5, Some(Who::Cook)),
            Kind::Trick => (Sfx::Trick, 0.5, Some(Who::Cook)),
            Kind::Habit => (Sfx::Habit, 0.55, Some(Who::Cook)),
            Kind::Find => (Sfx::Find, 0.45, Some(Who::Cook)),
            // The pan speaks for itself.
            Kind::Dish => return None,
            Kind::Mess => (Sfx::Dull, 0.4, None),
        },
        Event::Stoked(_) => (Sfx::Stoke, 0.7, None),
        Event::PutOn { .. } => (Sfx::Sizzle, 0.5, None),
        Event::Cooked(_, State::Done) => (Sfx::Ready, 0.5, None),
        Event::Cooked(_, State::Burnt) => (Sfx::Burnt, 0.55, None),
        Event::Served { .. } => (Sfx::Serve, 0.6, None),
        Event::Taken { by, .. } => (Sfx::Munch, 0.6, Some(Who::Guest(*by))),
        Event::BurnerCold(_) => (Sfx::Frost, 0.5, None),
        Event::NewBurner => (Sfx::Burner, 0.6, None),
        Event::Struck { to, lost, harm, blocked } => {
            let sound = match (to, harm) {
                _ if *lost <= 0 && *blocked > 0 => (Sfx::Lid, 0.5),
                _ if *lost <= 0 => return None,
                (_, Harm::Loss) => (Sfx::Flame, 0.4),
                (Who::Cook, _) => (Sfx::Hurt, 0.9),
                (Who::Guest(_), Harm::Splash) => (Sfx::Chop, 0.42),
                (Who::Guest(_), Harm::Hit) if *lost >= 14 => (Sfx::ChopHard, 0.7),
                (Who::Guest(_), Harm::Hit) => (Sfx::Chop, 0.58),
            };
            (sound.0, sound.1, Some(*to))
        }
        Event::NoEffect(who) => (Sfx::Dull, 0.5, Some(*who)),
        Event::Fed(guest, _) => (Sfx::Munch, 0.6, Some(Who::Guest(*guest))),
        Event::Healed(who, _) => (Sfx::Heal, 0.5, Some(*who)),
        Event::GotBlock(who, _) => (Sfx::Lid, 0.3, Some(*who)),
        Event::BlockBroke(who) => (Sfx::Dull, 0.4, Some(*who)),
        Event::Status(who, status, amount) if *amount > 0 => {
            let sound = match status {
                Status::Edge => (Sfx::Hone, 0.5),
                status if status.def().bad => (Sfx::Bad, 0.32),
                _ => (Sfx::Good, 0.34),
            };
            (sound.0, sound.1, Some(*who))
        }
        Event::LayerOn(_) => (Sfx::Layer, 0.5, Some(Who::Cook)),
        Event::LayerServed(_) => (Sfx::Layer, 0.4, Some(Who::Cook)),
        Event::LayerFell(_) => (Sfx::Splat, 0.55, Some(Who::Cook)),
        Event::PileFell => (Sfx::Crash, 0.95, Some(Who::Cook)),
        Event::Learned(_) => (Sfx::Find, 0.5, Some(Who::Cook)),
        Event::ToolWorks(_) => (Sfx::Tool, 0.4, None),
        Event::SauceUsed(_) => (Sfx::Bottle, 0.6, Some(Who::Cook)),
        Event::Coins(coins) if *coins > 0 => (Sfx::Coin, 0.5, None),
        Event::GuestActs(guest) => (Sfx::Step, 0.4, Some(Who::Guest(*guest))),
        Event::GuestComes(guest) => (Sfx::Knock, 0.6, Some(Who::Guest(*guest))),
        Event::GuestLeaves(guest, exit) => {
            let sound = match exit {
                Exit::Beaten => (Sfx::Beaten, 0.7),
                Exit::Full => (Sfx::Full, 0.6),
                Exit::Broken => (Sfx::Broken, 0.7),
            };
            (sound.0, sound.1, Some(Who::Guest(*guest)))
        }
        Event::TierFalls(guest) => (Sfx::Splat, 0.8, Some(Who::Guest(*guest))),
        Event::CookDown => (Sfx::Down, 0.9, None),
        Event::CookRises => (Sfx::Rise, 0.8, None),
        Event::Won => (Sfx::Won, 0.6, None),
        _ => return None,
    })
}

/// Stretches samples to another rate. Good enough for the noise of an echo.
fn resample(samples: &[f32], factor: f32) -> Vec<f32> {
    let at = |index: usize| samples.get(index).copied().unwrap_or(0.0);
    (0..(samples.len() as f32 * factor) as usize)
        .map(|index| {
            let place = index as f32 / factor;
            let (left, right) = (at(place as usize), at(place as usize + 1));
            left + (right - left) * place.fract()
        })
        .collect()
}
