//! The music: a waltz of 32 bars that loops, in five layers.
//!
//! The piece is written for this game. It stands in D minor and limps a little: the second beat
//! always comes too early. The accordion tells the tune in the first eight bars, climbs in the
//! next eight, remembers better days in F major, and comes home late.

use crate::synth::{
    BELL, IRON, LID, Mix, PORCELAIN, RATE, WOOD, air, glide, grains, pitch, pluck, reed, samples,
    sine, strike,
};

pub const BARS: usize = 32;

/// 150 beats per minute, three to a bar.
const BEAT: f32 = 0.4;

/// So much too early comes the second beat, in beats.
const LIMP: f32 = 0.07;

/// Bars that a note can ring into. The loop starts with their echo.
const TAIL: usize = 2;

pub fn bar_samples() -> usize {
    samples(BEAT * 3.0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Stem {
    /// Soft chords that can play alone, like a pot that simmers.
    Simmer,
    /// Plucked strings: the bass, and two chords after it.
    Strings,
    /// The tune, on an accordion.
    Reed,
    /// Pots, lids and spoons for a fight.
    Pots,
    /// A tuba and a dinner bell for bosses.
    Dinner,
}

impl Stem {
    pub const ALL: [Self; 5] = [Self::Simmer, Self::Strings, Self::Reed, Self::Pots, Self::Dinner];

    fn gain(self) -> f32 {
        match self {
            Self::Simmer => 0.085,
            Self::Strings => 0.36,
            Self::Reed => 0.115,
            Self::Pots => 0.30,
            Self::Dinner => 0.27,
        }
    }
}

/// Renders one bar at a time, so that a game can spread the work over frames.
pub struct StemRenderer {
    stem: Stem,
    bar: usize,
    ahead: Vec<f32>,
}

impl StemRenderer {
    pub fn new(stem: Stem) -> Self {
        let mut renderer = Self { stem, bar: 0, ahead: vec![0.0; bar_samples() * (TAIL + 1)] };
        // The echo of the last bars belongs to the first ones.
        for bar in BARS - TAIL..BARS {
            renderer.play(bar);
            renderer.shift();
        }
        renderer
    }

    /// The next bar of the loop, or none after the last one.
    pub fn next_bar(&mut self) -> Option<Vec<f32>> {
        if self.bar == BARS {
            return None;
        }
        self.play(self.bar);
        self.bar += 1;
        Some(self.shift())
    }

    /// Takes the finished bar and moves the rest forward.
    fn shift(&mut self) -> Vec<f32> {
        let rest = self.ahead.split_off(bar_samples());
        let mut done = std::mem::replace(&mut self.ahead, rest);
        self.ahead.resize(bar_samples() * (TAIL + 1), 0.0);
        for sample in &mut done {
            *sample *= self.stem.gain();
        }
        done
    }

    fn add(&mut self, beat: f32, loudness: f32, part: &[f32]) {
        let start = samples(beat * BEAT);
        for (sample, add) in self.ahead[start..].iter_mut().zip(part) {
            *sample += add * loudness;
        }
    }

    fn play(&mut self, bar: usize) {
        match self.stem {
            Stem::Simmer => self.simmer(bar),
            Stem::Strings => self.strings(bar),
            Stem::Reed => self.tune(bar),
            Stem::Pots => self.pots(bar),
            Stem::Dinner => self.dinner(bar),
        }
    }

    fn simmer(&mut self, bar: usize) {
        for (voice, &note) in CHORDS[bar].notes.iter().enumerate() {
            let tone = pad(pitch(f32::from(note)), voice);
            self.add(0.0, 1.0, &tone);
        }
    }

    fn strings(&mut self, bar: usize) {
        let chord = &CHORDS[bar];
        let seed = bar as u32 * 17;
        self.add(0.0, 0.95, &pluck(1.5, pitch(f32::from(chord.bass)), 0.3, seed + 3));
        for (beat, touch) in [(1.0 - LIMP, 0.34), (2.0, 0.27)] {
            for (index, &note) in chord.notes.iter().enumerate() {
                let hertz = pitch(f32::from(note) + 12.0);
                // A finger damps the string at once.
                let tone = damped(pluck(0.3, hertz, 0.42, seed + index as u32 * 5 + 40));
                self.add(beat + index as f32 * 0.02, touch, &tone);
            }
        }
        // Before a new line, the bass walks.
        if bar % 8 == 7 {
            let next = f32::from(CHORDS[(bar + 1) % BARS].bass);
            for (beat, below) in [(1.5, 3.0), (2.0, 2.0), (2.5, 1.0)] {
                self.add(beat, 0.55, &pluck(0.5, pitch(next - below), 0.3, seed + 90));
            }
        }
    }

    fn tune(&mut self, bar: usize) {
        for &(beat, note, beats) in TUNE[bar] {
            let touch = if beat == 0.0 { 1.0 } else { 0.82 };
            let hertz = pitch(f32::from(note));
            self.add(beat, touch, &reed(beats * BEAT * 0.94, hertz, touch));
            // A sixth below, as long as the tune stays on a note.
            if beats >= 1.5 {
                self.add(beat, 0.34, &reed(beats * BEAT * 0.9, pitch(f32::from(note) - 9.0), 0.7));
            }
        }
    }

    fn pots(&mut self, bar: usize) {
        let seed = bar as u32;
        let pot = Mix::default()
            .add(0.0, 1.0, &glide(0.3, 150.0, 62.0, 11.0))
            .add(0.0, 0.25, &strike(0.3, 196.0, &IRON))
            .done(1.0);
        self.add(0.0, 0.9, &pot);
        let lid = Mix::default()
            .add(0.0, 0.5, &strike(0.22, 640.0, &LID))
            .add(0.0, 0.6, &air(0.06, 3200.0, 2300.0, 0.9, 0.04, 21))
            .done(1.0);
        self.add(1.0 - LIMP, 0.26, &damped(lid.clone()));
        self.add(2.0, 0.20, &damped(lid));
        // Spoons on the edge of the table.
        let spoon = |high: bool| strike(0.07, if high { 1650.0 } else { 1240.0 }, &WOOD);
        for (step, loudness) in [(1_u8, 0.20), (3, 0.26), (4, 0.14), (5, 0.30)] {
            self.add(f32::from(step) * 0.5, loudness, &spoon(step % 2 == 1));
        }
        // Every fourth bar somebody chops an onion.
        if bar % 4 == 3 {
            for step in 0..6_u8 {
                let loudness = 0.16 + 0.05 * f32::from(step);
                self.add(1.5 + f32::from(step) * 0.25, loudness, &strike(0.06, 520.0, &WOOD));
            }
        }
        if bar % 8 == 5 {
            self.add(2.5, 0.16, &strike(0.3, 2050.0, &PORCELAIN));
        }
        if bar.is_multiple_of(2) {
            self.add(0.5, 0.09, &grains(0.5, 60.0, 3600.0, seed + 5));
        }
    }

    fn dinner(&mut self, bar: usize) {
        for &(beat, note, beats) in LOW[bar % LOW.len()] {
            self.add(beat, 1.0, &tuba(beats * BEAT * 0.92, pitch(f32::from(note))));
        }
        if bar.is_multiple_of(4) {
            self.add(0.0, 0.42, &strike(2.2, pitch(62.0), &BELL));
        }
        // Forks beat on the table, faster towards the end of a line.
        let steps = if bar % 8 >= 6 { 12 } else { 6 };
        for step in 0..steps {
            let beat = step as f32 * 3.0 / steps as f32;
            let loudness = if step % 2 == 0 { 0.24 } else { 0.12 };
            self.add(beat, loudness, &strike(0.09, 330.0, &WOOD));
        }
    }
}

/// A chord note of a harmonium that fades in and out over its bar.
fn pad(hertz: f32, voice: usize) -> Vec<f32> {
    let seconds = BEAT * 3.0 + 0.5;
    let waver = 0.4 + 0.11 * voice as f32;
    let (mut phase, mut second) = (0.0_f32, 0.3_f32);
    (0..samples(seconds))
        .map(|index| {
            let time = index as f32 / RATE;
            phase = (phase + hertz / RATE).fract();
            second = (second + hertz * 1.0031 / RATE).fract();
            let loud = (time * 3.2).min(1.0) * ((seconds - time) * 2.4).min(1.0);
            let breath = 0.85 + 0.15 * sine(time * waver);
            let tone = sine(phase)
                + 0.7 * sine(second)
                + 0.3 * sine(phase * 2.0)
                + 0.16 * sine(second * 3.0);
            tone * loud * breath
        })
        .collect()
}

/// A round, low horn that needs a moment to speak.
fn tuba(seconds: f32, hertz: f32) -> Vec<f32> {
    let mut phase = 0.0_f32;
    (0..samples(seconds))
        .map(|index| {
            let time = index as f32 / RATE;
            let scoop = 1.0 - 0.05 * (-time * 30.0).exp();
            phase = (phase + hertz * scoop / RATE).fract();
            let loud = (time * 22.0).min(1.0) * ((seconds - time) * 12.0).min(1.0);
            let bright = 0.35 + 0.65 * (-time * 5.0).exp();
            let tone = sine(phase)
                + bright * (0.75 * sine(phase * 2.0) + 0.5 * sine(phase * 3.0))
                + bright * 0.25 * sine(phase * 4.0);
            tone * loud * 0.5
        })
        .collect()
}

/// Lets a sound die quickly, as if a hand lay on it.
fn damped(mut part: Vec<f32>) -> Vec<f32> {
    for (index, sample) in part.iter_mut().enumerate() {
        *sample *= (-(index as f32) / RATE * 13.0).exp();
    }
    part
}

struct Chord {
    bass: u8,
    notes: [u8; 3],
}

const fn chord(bass: u8, notes: [u8; 3]) -> Chord {
    Chord { bass, notes }
}

const D_MINOR: Chord = chord(38, [57, 62, 65]);
const D_MINOR_LOW: Chord = chord(45, [57, 62, 65]);
const A_SEVEN: Chord = chord(45, [55, 61, 64]);
const A_SEVEN_LOW: Chord = chord(40, [55, 61, 64]);
const E_HALF: Chord = chord(40, [55, 58, 62]);
const B_FLAT_SEVEN: Chord = chord(46, [56, 62, 65]);

const CHORDS: [Chord; BARS] = [
    // The tune.
    D_MINOR,
    D_MINOR_LOW,
    chord(43, [58, 62, 64]),
    A_SEVEN,
    D_MINOR,
    B_FLAT_SEVEN,
    E_HALF,
    A_SEVEN_LOW,
    // The climb.
    D_MINOR,
    chord(42, [57, 60, 62]),
    chord(43, [55, 58, 62]),
    chord(38, [55, 58, 62]),
    chord(37, [55, 58, 64]),
    A_SEVEN,
    D_MINOR,
    A_SEVEN_LOW,
    // Better days.
    chord(41, [57, 60, 65]),
    chord(40, [55, 58, 60]),
    chord(41, [57, 60, 65]),
    chord(39, [57, 60, 65]),
    chord(46, [58, 62, 65]),
    chord(47, [56, 62, 65]),
    chord(36, [55, 58, 64]),
    A_SEVEN,
    // The way home.
    D_MINOR,
    chord(36, [57, 62, 65]),
    B_FLAT_SEVEN,
    B_FLAT_SEVEN,
    E_HALF,
    A_SEVEN,
    D_MINOR,
    A_SEVEN_LOW,
];

/// Beat, MIDI note and length in beats.
type Note = (f32, u8, f32);

const TUNE: [&[Note]; BARS] = [
    &[(0.5, 69, 0.5), (1.0, 74, 0.5), (1.5, 76, 0.5), (2.0, 77, 1.0)],
    &[(0.0, 76, 0.5), (0.5, 73, 0.5), (1.0, 74, 2.0)],
    &[(0.5, 74, 0.5), (1.0, 79, 0.5), (1.5, 77, 0.5), (2.0, 76, 1.0)],
    &[(0.0, 73, 1.5), (1.5, 76, 0.5), (2.0, 69, 1.0)],
    &[(0.5, 69, 0.5), (1.0, 77, 0.5), (1.5, 76, 0.5), (2.0, 74, 1.0)],
    &[(0.0, 68, 1.0), (1.0, 74, 1.0), (2.0, 77, 1.0)],
    &[(0.0, 79, 1.0), (1.0, 82, 0.5), (1.5, 81, 0.5), (2.0, 79, 1.0)],
    &[(0.0, 76, 0.5), (0.5, 77, 0.5), (1.0, 76, 0.5), (1.5, 73, 0.5), (2.0, 69, 1.0)],
    &[(0.0, 74, 1.0), (1.0, 77, 0.5), (1.5, 81, 0.5), (2.0, 86, 1.0)],
    &[(0.0, 84, 1.5), (1.5, 81, 0.5), (2.0, 78, 1.0)],
    &[(0.0, 79, 0.5), (0.5, 81, 0.5), (1.0, 82, 1.0), (2.0, 74, 1.0)],
    &[(1.0, 79, 0.5), (1.5, 77, 0.5), (2.0, 76, 0.5), (2.5, 74, 0.5)],
    &[(0.0, 76, 1.0), (1.0, 79, 1.0), (2.0, 82, 1.0)],
    &[(0.0, 81, 0.5), (0.5, 79, 0.5), (1.0, 77, 0.5), (1.5, 76, 0.5), (2.0, 73, 1.0)],
    &[(0.0, 74, 2.0)],
    &[(0.0, 69, 0.5), (0.5, 71, 0.5), (1.0, 73, 1.0)],
    &[(0.0, 72, 1.0), (1.0, 81, 1.5), (2.5, 79, 0.5)],
    &[(0.0, 77, 0.5), (0.5, 76, 0.5), (1.0, 70, 1.0), (2.0, 72, 1.0)],
    &[(0.0, 72, 1.0), (1.0, 81, 1.0), (2.0, 84, 1.0)],
    &[(0.0, 75, 1.5), (1.5, 77, 0.5), (2.0, 81, 1.0)],
    &[(0.0, 82, 1.0), (1.0, 86, 1.0), (2.0, 82, 0.5), (2.5, 77, 0.5)],
    &[(0.0, 80, 1.0), (1.0, 77, 1.0), (2.0, 74, 1.0)],
    &[
        (0.0, 72, 0.5),
        (0.5, 76, 0.5),
        (1.0, 79, 0.5),
        (1.5, 82, 0.5),
        (2.0, 81, 0.5),
        (2.5, 79, 0.5),
    ],
    &[(0.0, 73, 1.0), (1.0, 76, 0.5), (1.5, 79, 0.5), (2.0, 81, 1.0)],
    &[(0.5, 69, 0.5), (1.0, 74, 0.5), (1.5, 76, 0.5), (2.0, 77, 1.0)],
    &[(0.0, 76, 0.5), (0.5, 77, 0.5), (1.0, 81, 1.0), (2.0, 77, 1.0)],
    &[(0.0, 86, 1.0), (1.0, 84, 0.5), (1.5, 82, 0.5), (2.0, 80, 1.0)],
    &[(0.0, 77, 1.5), (1.5, 80, 0.5), (2.0, 74, 1.0)],
    &[(0.0, 76, 0.5), (0.5, 79, 0.5), (1.0, 82, 1.0), (2.0, 79, 1.0)],
    &[(0.0, 81, 0.5), (0.5, 76, 0.5), (1.0, 77, 0.5), (1.5, 76, 0.5), (2.0, 73, 1.0)],
    &[(0.0, 74, 1.0), (1.0, 69, 1.0), (2.0, 62, 1.0)],
    &[],
];

/// The tuba, for every line of eight bars.
const LOW: [&[Note]; 8] = [
    &[(0.0, 38, 1.0), (1.5, 45, 0.5), (2.0, 38, 0.7)],
    &[(0.0, 37, 1.0), (2.0, 33, 0.8)],
    &[(0.0, 36, 1.0), (1.5, 43, 0.5), (2.0, 36, 0.7)],
    &[(0.0, 35, 1.0), (2.0, 33, 0.8)],
    &[(0.0, 34, 1.0), (1.5, 41, 0.5), (2.0, 34, 0.7)],
    &[(0.0, 34, 1.5), (2.0, 38, 0.8)],
    &[(0.0, 33, 0.8), (1.0, 34, 0.8), (2.0, 35, 0.8)],
    &[(0.0, 33, 2.0), (2.5, 37, 0.4)],
];
