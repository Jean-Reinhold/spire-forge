//! The loop that ties input, flow, pictures and sound together.

use std::cell::RefCell;
use std::rc::Rc;

use carnage_audio::Sfx;
use carnage_core::content::guests::Rank;
use carnage_core::fight::{Event, Refusal as Unfit};
use carnage_core::progress::Unlocked;
use carnage_core::run::{Choice, NO_ROOM, News as Found, Refusal, Stage};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Document, Window};

use crate::audio::{Place, Speaker};
use crate::awake::Awake;
use crate::flow::{Command, Flow, Grip, News, Now, Page, Slider, Switch};
use crate::input::{Controls, Device, Wish, listen};
use crate::save::{PROGRESS, Settings, Vault};
use crate::show::Show;
use crate::ui::{self, Moment, Ui};

/// The longest step of a frame. A page that was hidden does not have to catch up.
const MOST_SECONDS: f32 = 0.1;

/// Pixels in a second that a fully pushed right stick scrolls a page.
const SCROLL_SPEED: f32 = 1300.0;

const DAY: f64 = 86_400_000.0;

struct App {
    window: Window,
    document: Document,
    controls: Controls,
    ui: Ui,
    /// None until the player touches the page.
    speaker: Option<Speaker>,
    awake: Awake,
    settings: Settings,
    flow: Flow,
    show: Show,
    last: f64,
    /// The browser was asked to protect the storage.
    protected: bool,
}

pub fn start() -> Result<(), String> {
    let window = web_sys::window().ok_or("There is no window.")?;
    let document = window.document().ok_or("There is no page.")?;
    let vault = Vault::new(&window);
    let calm = window
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|query| query.matches());
    let settings = vault.settings().unwrap_or_else(|| Settings { calm, ..Settings::default() });
    let mut app = App {
        controls: Controls::new(&window),
        ui: Ui::new(&document)?,
        speaker: None,
        awake: Awake::default(),
        window,
        document,
        settings,
        flow: Flow::new(vault),
        show: Show::default(),
        last: 0.0,
        protected: false,
    };
    app.ui.set_calm(app.settings.calm);
    app.refresh(&[]);
    uncover(&app.document);

    let app = Rc::new(RefCell::new(app));
    watch_page(&app);
    run_frames(app);
    Ok(())
}

/// Removes the loading page once the fonts are there, so that no text jumps.
fn uncover(document: &Document) {
    let Some(loading) = document.get_element_by_id("loading") else { return };
    let done = Closure::once_into_js(move |_: JsValue| loading.remove());
    if let Ok(ready) = document.fonts().ready() {
        let _ = js_sys::Reflect::get(&ready, &"then".into())
            .ok()
            .and_then(|then| then.dyn_into::<js_sys::Function>().ok())
            .and_then(|then| then.call2(&ready, &done, &done).ok());
    }
}

/// Reacts to other tabs, to a controller that is gone, to the full screen, and to the first
/// touch.
fn watch_page(app: &Rc<RefCell<App>>) {
    let (window, document) = {
        let app = app.borrow();
        (app.window.clone(), app.document.clone())
    };
    // Only the other tabs of the game get this event.
    let held = Rc::clone(app);
    listen::<web_sys::StorageEvent>(&window, "storage", true, move |event| {
        let mut app = held.borrow_mut();
        if event.key().is_none_or(|key| key == PROGRESS) {
            app.flow.progress = app.flow.vault.progress();
        }
        if app.flow.run.is_none() {
            app.refresh(&[]);
        }
    });
    for name in ["pointerdown", "keydown", "touchend"] {
        let held = Rc::clone(app);
        listen::<web_sys::Event>(&window, name, true, move |_| held.borrow_mut().wake_speaker());
    }
    let held = Rc::clone(app);
    listen::<web_sys::Event>(&document, "visibilitychange", true, move |_| {
        let app = held.borrow();
        let change = if app.document.hidden() { Speaker::sleep } else { Speaker::wake };
        app.speaker.iter().for_each(change);
    });
    // An empty battery must not surprise anybody.
    let held = Rc::clone(app);
    listen::<web_sys::Event>(&window, "gamepaddisconnected", true, move |_| {
        let mut app = held.borrow_mut();
        let holds = matches!(app.controls.device(), Device::Pad | Device::PlayStation);
        if holds && app.flow.is_fighting() {
            app.obey(Command::Open(Page::Menu));
        }
    });
    let held = Rc::clone(app);
    listen::<web_sys::Event>(&document, "fullscreenchange", true, move |_| {
        let mut app = held.borrow_mut();
        if app.flow.page() == Some(Page::Settings) {
            app.refresh(&[]);
        }
    });
    let held = Rc::clone(app);
    listen::<web_sys::Event>(&document, "pointerdown", true, move |_| {
        let mut app = held.borrow_mut();
        if app.show.is_theirs() {
            app.show.hurry();
        }
    });
    listen::<web_sys::Event>(&document, "contextmenu", false, |event| event.prevent_default());
}

/// The closure of the next frame. It holds itself, so it lives as long as the page.
type FrameLoop = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;

fn run_frames(app: Rc<RefCell<App>>) {
    let next: FrameLoop = Rc::new(RefCell::new(None));
    let handle = Rc::clone(&next);
    let window = app.borrow().window.clone();
    let request = move |next: &FrameLoop| {
        if let Some(closure) = next.borrow().as_ref() {
            let _ = window.request_animation_frame(closure.as_ref().unchecked_ref());
        }
    };
    let ask = request.clone();
    *next.borrow_mut() = Some(Closure::new(move |now: f64| {
        app.borrow_mut().frame(now);
        ask(&handle);
    }));
    request(&next);
}

/// Commands that change something at the table. They wait for the player's turn.
fn is_move(command: &Command) -> bool {
    matches!(
        command,
        Command::Do(_)
            | Command::Take(_)
            | Command::Use
            | Command::Guest(_)
            | Command::Burn
            | Command::Play(..)
            | Command::Stoke(_)
            | Command::Serve(..)
            | Command::PourAway
            | Command::EndTurn
            | Command::Mark(_)
            | Command::Answer
    )
}

/// The sound of a button. What happens at the table has sounds of its own.
fn sound_of(command: &Command) -> (Sfx, f32) {
    match command {
        Command::Open(_) | Command::Back => (Sfx::Page, 0.5),
        Command::Take(_) | Command::Mark(_) => (Sfx::Card, 0.4),
        Command::Drop => (Sfx::Card, 0.3),
        Command::Do(choice) => match choice {
            Choice::Door(_) => (Sfx::Door, 0.7),
            Choice::BuyCard(_)
            | Choice::BuyTool(_)
            | Choice::BuySauce(_)
            | Choice::BuySpice(_)
            | Choice::BuyRemoval => (Sfx::Buy, 0.6),
            Choice::Eat | Choice::Rest => (Sfx::Heal, 0.6),
            Choice::Gift(_)
            | Choice::TakeCard(_)
            | Choice::TakeTool(_)
            | Choice::TakeSauce
            | Choice::TakeThing(_)
            | Choice::Pick(_) => (Sfx::Find, 0.5),
            _ => (Sfx::Press, 0.45),
        },
        _ => (Sfx::Press, 0.45),
    }
}

impl App {
    fn frame(&mut self, now: f64) {
        let dt = if self.last > 0.0 { ((now - self.last) / 1000.0) as f32 } else { 0.0 };
        self.last = now;
        let dt = dt.clamp(0.0, MOST_SECONDS);

        let navigator = self.window.navigator();
        if self.controls.poll(&navigator, dt) {
            self.wake_speaker();
        }
        self.ui.set_device(self.controls.device());
        for wish in self.controls.wishes() {
            self.grant(wish);
        }
        for command in self.ui.commands() {
            self.obey(command);
        }
        let scroll = self.controls.scroll();
        if scroll != 0.0 {
            self.ui.scroll(f64::from(scroll * SCROLL_SPEED * dt));
        }
        if self.flow.page().is_none()
            && let Some(events) = self.show.step(dt, self.settings.fast)
        {
            if let Some(speaker) = &mut self.speaker {
                speaker.absorb(&events);
            }
            self.refresh(&events);
        }
        self.awake.set(&navigator, self.flow.run.is_some());
        if let Some(speaker) = &mut self.speaker {
            // A sound that fails must not stop the game.
            let _ = speaker.work();
        }
    }

    // Sound

    /// Browsers want a touch before the first sound.
    fn wake_speaker(&mut self) {
        if self.speaker.is_none() && !self.settings.muted {
            self.speaker = Speaker::new().ok();
            if let Some(speaker) = &mut self.speaker {
                speaker.tune(&self.settings);
                speaker.go(place_of(&self.flow));
            }
        }
        if let Some(speaker) = &self.speaker {
            speaker.wake();
        }
    }

    fn play(&mut self, (sound, volume): (Sfx, f32)) {
        if let Some(speaker) = &mut self.speaker {
            speaker.play(sound, volume);
        }
    }

    /// Changes the music when the player comes to another place.
    fn change_music(&mut self) {
        let place = place_of(&self.flow);
        // Until a fight has ended for the eye, it goes on for the ear.
        let fights = matches!(place, Place::Fight | Place::Dinner);
        if self.show.is_running() && !fights {
            return;
        }
        let is_new = self.speaker.as_mut().is_some_and(|speaker| speaker.go(place));
        let won = self.flow.run.as_ref().is_some_and(|run| match &run.stage {
            Stage::Over(end) => end.won.is_some(),
            _ => false,
        });
        match place {
            Place::Dinner if is_new => self.play((Sfx::Dinner, 0.8)),
            Place::Over if is_new => self.play((if won { Sfx::Feast } else { Sfx::Home }, 0.7)),
            _ => {}
        }
    }

    // Wishes and commands

    fn grant(&mut self, wish: Wish) {
        if self.show.is_theirs() && self.flow.page().is_none() && wish != Wish::Menu {
            return self.show.hurry();
        }
        let fighting = self.flow.is_fighting();
        match wish {
            Wish::Mute => self.obey(Command::Flip(Switch::Muted)),
            Wish::Back => self.obey(self.flow.way_out()),
            Wish::Menu if self.flow.page().is_some() => self.obey(Command::Back),
            Wish::Menu if self.flow.run.as_ref().is_some_and(|run| !run.is_over()) => {
                self.obey(Command::Open(Page::Menu));
            }
            Wish::Deck if self.flow.page() == Some(Page::Deck) => self.obey(Command::Back),
            Wish::Deck if self.flow.run.is_some() && self.flow.page().is_none() => {
                self.obey(Command::Open(Page::Deck));
            }
            Wish::Pick(number) if fighting => self.take_number(number as usize),
            Wish::Pick(number) => self.ui.pick(number),
            Wish::Burner(number) if fighting => {
                self.obey(Command::Take(Grip::Dish(number as usize)));
            }
            Wish::Fire if fighting => {
                let held = match self.flow.grip {
                    Some(Grip::Card(uid)) => Some(uid),
                    _ => self.ui.focused_card(),
                };
                if let Some(uid) = held {
                    self.obey(Command::Stoke(uid));
                }
            }
            Wish::EndTurn if fighting => self.obey(Command::EndTurn),
            Wish::Menu | Wish::Deck | Wish::Burner(_) | Wish::Fire | Wish::EndTurn => {}
            _ => self.ui.navigate(wish),
        }
    }

    /// A number key at the table: a card of the hand, or of the question that is asked.
    fn take_number(&mut self, number: usize) {
        let Some(fight) = self.flow.fight() else { return };
        if fight.ask.is_some() {
            self.obey(Command::Mark(number));
        } else if let Some(card) = fight.hand.get(number) {
            let uid = card.uid;
            self.obey(Command::Take(Grip::Card(uid)));
        }
    }

    fn obey(&mut self, command: Command) {
        match command {
            Command::Touched => return self.play((Sfx::Touch, 0.5)),
            Command::Slide(slider, value) => return self.slide(slider, value),
            Command::Flip(switch) => return self.flip(switch),
            Command::Fullscreen => return self.toggle_fullscreen(),
            _ => {}
        }
        if self.show.is_theirs() && is_move(&command) {
            return self.show.hurry();
        }
        let now = Now { seed: (js_sys::Math::random() * 9e15) as u64, day: today() };
        let sound = sound_of(&command);
        let news = self.flow.obey(command, now);
        match news {
            News::Nothing | News::Table => {}
            News::Refused(Refusal::Fight(Unfit::NeedsTarget)) => self.play(sound),
            News::Refused(_) => self.play((Sfx::Refuse, 0.5)),
            _ => self.play(sound),
        }
        self.tell(news);
    }

    /// Turns what changed into picture and sound.
    fn tell(&mut self, news: News) {
        match news {
            News::Nothing => return,
            // The guests light up, and the player chooses one of them.
            News::Refused(Refusal::Fight(Unfit::NeedsTarget)) => {}
            News::Refused(refusal) => return self.ui.toast(refusal.text()),
            News::Stage if !self.protected => {
                self.protected = true;
                Vault::protect(&self.window.navigator());
            }
            _ => {}
        }
        let beats = self.flow.take_beats();
        if self.flow.run.is_none() {
            self.show.clear();
        }
        self.show.add(beats);
        self.say_what_was_found();
        let steers = !matches!(self.controls.device(), Device::Mouse | Device::Touch);
        // A card was played, or put back. Whoever steers goes on with the next one.
        let put_down = news == News::Changed && self.flow.grip.is_none();
        if steers && self.flow.is_fighting() && (news == News::Table || put_down) {
            self.ui.point_at_hand();
        }
        // While something still happens, the page follows it beat by beat.
        if self.show.is_running() && self.flow.page().is_none() && news != News::Changed {
            return;
        }
        self.refresh(&[]);
        if let News::Closed(page) = news {
            // The focus returns to the button that opened the page.
            self.ui.point_at(&Command::Open(page));
        }
        let waits = self.document.query_selector("[data-aims]:not(.card)").ok().flatten().is_some();
        if steers && waits {
            self.ui.point_at_guests();
        }
    }

    /// Things that the run found without a page that shows them.
    fn say_what_was_found(&mut self) {
        let Some(run) = &mut self.flow.run else { return };
        let quiet = matches!(run.stage, Stage::Loot(_) | Stage::Over(_));
        for found in std::mem::take(&mut run.news) {
            let text = match found {
                Found::Tool(tool) => format!("{} goes along.", tool.def().name),
                Found::Sauce(sauce) => format!("{} is in your apron.", sauce.def().name),
                Found::NoRoom(sauce) => {
                    format!("No room for {}. You get {NO_ROOM} coins for it.", sauce.def().name)
                }
                Found::Card(card) => format!("{} is in your deck.", card.def().name),
                Found::Seasoned(card) => match card.spice {
                    Some(spice) => format!("{} is on {}.", spice.name(), card.def().name),
                    None => continue,
                },
                Found::Removed(card) => format!("{} stays here.", card.def().name),
                Found::Health(health) if health > 0 && !quiet => {
                    format!("{health} health is back.")
                }
                Found::Health(health) if health < 0 => format!("{} health is gone.", -health),
                Found::MaxHealth(health) => format!("Your maximum health is {health} higher."),
                Found::Health(_) | Found::Coins(_) => continue,
            };
            self.ui.toast(&text);
        }
        for new in &self.flow.unlocked {
            if let Unlocked::Cook(cook) = new {
                self.ui.toast(&format!("{} is waiting at the front door.", cook.def().name));
            }
        }
    }

    fn slide(&mut self, slider: Slider, value: f32) {
        match slider {
            Slider::Music => self.settings.music = value,
            Slider::Effects => self.settings.effects = value,
        }
        self.keep_settings();
        if slider == Slider::Effects {
            self.play((Sfx::Plate, 0.6));
        }
    }

    fn flip(&mut self, switch: Switch) {
        let settings = &mut self.settings;
        match switch {
            Switch::Muted => settings.muted = !settings.muted,
            Switch::Calm => settings.calm = !settings.calm,
            Switch::Fast => settings.fast = !settings.fast,
            Switch::Hints => {
                settings.hints = !settings.hints;
                if settings.hints {
                    self.flow.forget_hints();
                }
            }
        }
        self.ui.set_calm(self.settings.calm);
        self.keep_settings();
        self.wake_speaker();
        self.play((Sfx::Press, 0.45));
        if self.flow.page() == Some(Page::Settings) {
            self.refresh(&[]);
        } else if switch == Switch::Muted {
            self.ui.toast(if self.settings.muted { "Sound off." } else { "Sound on." });
        }
    }

    fn keep_settings(&self) {
        self.flow.vault.keep_settings(&self.settings);
        if let Some(speaker) = &self.speaker {
            speaker.tune(&self.settings);
        }
    }

    fn toggle_fullscreen(&self) {
        if self.document.fullscreen_element().is_some() {
            self.document.exit_fullscreen();
        } else if let Some(root) = self.document.document_element() {
            // Phones can refuse. The game works without it.
            let _ = root.request_fullscreen();
        }
    }

    /// Shows the page that fits the state. `events` are what happened in this moment.
    fn refresh(&mut self, events: &[Event]) {
        let on = self.document.fullscreen_element().is_some();
        let moment = Moment {
            table: self.show.table(),
            busy: self.show.is_theirs(),
            full_screen: self.document.fullscreen_enabled().then_some(on),
            day: today(),
        };
        let shown = ui::content(&self.flow, &self.settings, moment);
        self.ui.show(shown, self.flow.page(), events);
        self.change_music();
    }
}

/// Where the run is, for the music.
fn place_of(flow: &Flow) -> Place {
    let Some(run) = &flow.run else { return Place::Title };
    match &run.stage {
        Stage::Fight(brawl) if brawl.rank == Rank::Boss => Place::Dinner,
        Stage::Fight(_) => Place::Fight,
        Stage::Lunch(_) | Stage::Shop(_) | Stage::Story(_) => Place::Company,
        Stage::Over(_) => Place::Over,
        Stage::Doors(_) | Stage::Loot(_) | Stage::Stove(_) | Stage::Pantry(_) => Place::House,
    }
}

fn today() -> u32 {
    (js_sys::Date::now() / DAY) as u32
}
