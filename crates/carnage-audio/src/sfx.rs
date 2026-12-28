//! The effects. Every one is a few voices of the synthesizer, put together like a recipe.

use crate::synth::{
    BELL, COMB, GLASS, IRON, LID, Mix, Noise, PORCELAIN, STEEL, WOOD, air, glide, grains, pitch,
    reed, rumble, strike, voice,
};

macro_rules! sounds {
    ($($(#[$doc:meta])* $name:ident,)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Sfx { $($(#[$doc])* $name,)* }

        impl Sfx {
            pub const ALL: &[Self] = &[$(Self::$name,)*];
        }
    };
}

sounds! {
    // The page
    Touch,
    Press,
    Refuse,
    Page,
    Door,
    Buy,
    Coin,

    // Cards
    Card,
    Shuffle,
    Slash,
    Trick,
    Habit,
    Bottle,
    Find,

    // The stove
    Sizzle,
    /// The timer: a dish is done.
    Ready,
    Burnt,
    Serve,
    Stoke,
    Frost,
    Burner,

    // Blows
    Chop,
    ChopHard,
    Hurt,
    Lid,
    Dull,
    Flame,

    // Guests
    Munch,
    Step,
    Knock,
    /// A guest leaves because it is full.
    Full,
    Beaten,
    Broken,

    // What a cook has
    Hone,
    Layer,
    Splat,
    Plate,
    Crash,
    Heal,
    Good,
    Bad,
    Tool,

    // The course of a night
    Turn,
    Dinner,
    Won,
    Down,
    Rise,
    /// Home, where it smells of bread.
    Home,
    Feast,
}

/// Notes after each other, struck on the same thing.
fn tune(modes: &[(f32, f32, f32)], seconds: f32, gap: f32, notes: &[f32], peak: f32) -> Vec<f32> {
    let mut mix = Mix::default();
    for (index, note) in notes.iter().enumerate() {
        mix = mix.add(index as f32 * gap, 1.0, &strike(seconds, pitch(*note), modes));
    }
    mix.done(peak)
}

/// Many pieces that hit the floor, more and more of them small.
fn shards(modes: &[(f32, f32, f32)], count: u16, seconds: f32, base: f32, seed: u32) -> Mix {
    let mut noise = Noise::new(seed);
    let mut mix = Mix::default();
    for index in 0..count {
        let along = f32::from(index) / f32::from(count);
        let at = seconds * along * along + noise.between(0.0, 0.03);
        let hertz = base * noise.between(0.7, 1.9);
        mix = mix.add(at, noise.between(0.35, 1.0) * (1.1 - along), &strike(0.3, hertz, modes));
    }
    mix
}

impl Sfx {
    pub fn render(self) -> Vec<f32> {
        let mix = Mix::default;
        match self {
            Self::Touch => mix().add(0.0, 1.0, &strike(0.05, 1500.0, &WOOD)).done(0.16),
            Self::Press => mix()
                .add(0.0, 1.0, &strike(0.12, 620.0, &WOOD))
                .add(0.0, 0.3, &air(0.03, 2600.0, 1500.0, 1.0, 0.05, 1))
                .done(0.45),
            Self::Refuse => mix()
                .add(0.0, 1.0, &strike(0.12, 205.0, &WOOD))
                .add(0.1, 0.8, &strike(0.12, 172.0, &WOOD))
                .done(0.5),
            Self::Page => mix().add(0.0, 1.0, &air(0.17, 2300.0, 5200.0, 1.1, 0.3, 2)).done(0.3),
            Self::Door => mix()
                .add(0.0, 0.9, &strike(0.2, 128.0, &WOOD))
                .add(0.0, 0.5, &rumble(0.3, 700.0, 180.0, 0.2, 3))
                .add(0.12, 0.35, &strike(0.9, 2093.0, &BELL))
                .add(0.21, 0.28, &strike(0.9, 1760.0, &BELL))
                .done(0.7),
            Self::Buy => mix()
                .add(0.0, 0.5, &grains(0.12, 500.0, 2600.0, 4))
                .add(0.08, 0.8, &strike(0.7, 1318.5, &BELL))
                .add(0.16, 1.0, &strike(0.9, 1975.5, &BELL))
                .add(0.2, 0.7, &strike(0.15, 190.0, &WOOD))
                .done(0.6),
            Self::Coin => mix()
                .add(0.0, 1.0, &strike(0.22, 2640.0, &STEEL))
                .add(0.055, 0.8, &strike(0.3, 3520.0, &STEEL))
                .done(0.4),

            Self::Card => mix().add(0.0, 1.0, &air(0.07, 3900.0, 2100.0, 0.9, 0.08, 5)).done(0.34),
            Self::Shuffle => {
                let mut all = mix();
                for index in 0..8_u8 {
                    let flick = air(0.06, 3600.0, 2400.0, 0.9, 0.1, 6 + u32::from(index));
                    all = all.add(f32::from(index) * 0.042, 0.7 + f32::from(index) * 0.04, &flick);
                }
                all.done(0.4)
            }
            Self::Slash => mix()
                .add(0.0, 1.0, &air(0.2, 5400.0, 1500.0, 0.45, 0.12, 7))
                .add(0.02, 0.16, &strike(0.5, 2350.0, &STEEL))
                .done(0.6),
            Self::Trick => mix()
                .add(0.0, 1.0, &air(0.24, 650.0, 1900.0, 1.0, 0.35, 8))
                .add(0.05, 0.2, &strike(0.12, 480.0, &WOOD))
                .done(0.5),
            Self::Habit => tune(&BELL, 1.1, 0.075, &[74.0, 77.0, 81.0, 86.0], 0.5),
            Self::Bottle => mix()
                .add(0.0, 1.0, &glide(0.06, 260.0, 980.0, 14.0))
                .add(0.13, 0.55, &glide(0.1, 210.0, 420.0, 16.0))
                .add(0.24, 0.5, &glide(0.1, 240.0, 470.0, 16.0))
                .add(0.34, 0.45, &glide(0.12, 270.0, 540.0, 15.0))
                .done(0.6),
            Self::Find => tune(&GLASS, 0.5, 0.06, &[81.0, 85.0, 88.0], 0.35),

            Self::Sizzle => mix()
                .add(0.0, 0.45, &strike(0.5, 330.0, &IRON))
                .add(0.03, 0.8, &air(1.0, 4600.0, 6600.0, 1.3, 0.06, 9))
                .add(0.05, 0.7, &grains(0.9, 150.0, 3800.0, 10))
                .done(0.5),
            Self::Ready => mix()
                .add(0.0, 1.0, &strike(1.2, 1568.0, &BELL))
                .add(0.13, 0.85, &strike(1.3, 2093.0, &BELL))
                .done(0.5),
            Self::Burnt => mix()
                .add(0.0, 1.0, &air(0.8, 3200.0, 620.0, 1.2, 0.08, 11))
                .add(0.0, 0.6, &rumble(0.6, 420.0, 110.0, 0.2, 12))
                .add(0.1, 0.4, &grains(0.5, 80.0, 1500.0, 13))
                .done(0.55),
            Self::Serve => mix()
                .add(0.0, 0.25, &air(0.16, 1200.0, 2600.0, 0.9, 0.5, 14))
                .add(0.09, 1.0, &strike(0.4, 1850.0, &PORCELAIN))
                .add(0.15, 0.5, &strike(0.3, 2480.0, &PORCELAIN))
                .done(0.55),
            Self::Stoke => mix()
                .add(0.0, 1.0, &rumble(0.7, 950.0, 150.0, 0.16, 15))
                .add(0.0, 0.7, &glide(0.3, 125.0, 48.0, 8.0))
                .add(0.12, 0.6, &grains(0.7, 80.0, 1700.0, 16))
                .done(0.75),
            Self::Frost => mix()
                .add(0.0, 0.7, &strike(0.7, 2960.0, &GLASS))
                .add(0.07, 0.6, &strike(0.7, 2349.0, &GLASS))
                .add(0.15, 0.6, &strike(0.8, 1865.0, &GLASS))
                .add(0.0, 0.3, &air(0.6, 6800.0, 3800.0, 0.7, 0.1, 17))
                .done(0.45),
            Self::Burner => mix()
                .add(0.0, 0.7, &strike(0.05, 2300.0, &WOOD))
                .add(0.11, 0.7, &strike(0.05, 2300.0, &WOOD))
                .add(0.22, 0.8, &strike(0.05, 2300.0, &WOOD))
                .add(0.25, 1.0, &rumble(0.5, 1200.0, 260.0, 0.12, 18))
                .done(0.6),

            Self::Chop => mix()
                .add(0.0, 1.0, &strike(0.14, 300.0, &WOOD))
                .add(0.0, 0.7, &glide(0.13, 190.0, 72.0, 18.0))
                .add(0.0, 0.5, &air(0.05, 4200.0, 1900.0, 0.8, 0.03, 19))
                .done(0.65),
            Self::ChopHard => mix()
                .add(0.0, 1.0, &strike(0.2, 178.0, &WOOD))
                .add(0.0, 1.0, &glide(0.28, 170.0, 46.0, 9.0))
                .add(0.0, 0.6, &air(0.09, 3600.0, 900.0, 0.8, 0.03, 20))
                .add(0.01, 0.18, &strike(0.5, 880.0, &STEEL))
                .done(0.9),
            Self::Hurt => mix()
                .add(0.0, 1.0, &glide(0.32, 176.0, 44.0, 8.0))
                .add(0.0, 0.7, &rumble(0.2, 1300.0, 240.0, 0.05, 21))
                .add(0.0, 0.35, &strike(0.2, 240.0, &WOOD))
                .done(0.95),
            Self::Lid => mix()
                .add(0.0, 1.0, &strike(0.7, 540.0, &LID))
                .add(0.0, 0.4, &strike(0.1, 260.0, &WOOD))
                .done(0.5),
            Self::Dull => mix().add(0.0, 1.0, &strike(0.14, 172.0, &WOOD)).done(0.4),
            Self::Flame => mix()
                .add(0.0, 1.0, &air(0.35, 900.0, 2400.0, 1.2, 0.25, 22))
                .add(0.03, 0.7, &grains(0.35, 120.0, 2100.0, 23))
                .done(0.42),

            Self::Munch => mix()
                .add(0.0, 1.0, &grains(0.08, 900.0, 1500.0, 24))
                .add(0.14, 0.9, &grains(0.08, 900.0, 1250.0, 25))
                .add(0.28, 0.7, &grains(0.1, 800.0, 1050.0, 26))
                .add(0.4, 0.4, &glide(0.12, 230.0, 120.0, 16.0))
                .done(0.6),
            Self::Step => mix()
                .add(0.0, 0.8, &strike(0.12, 145.0, &WOOD))
                .add(0.0, 0.5, &rumble(0.14, 500.0, 160.0, 0.2, 27))
                .done(0.4),
            Self::Knock => mix()
                .add(0.0, 1.0, &strike(0.14, 252.0, &WOOD))
                .add(0.15, 0.9, &strike(0.14, 240.0, &WOOD))
                .add(0.34, 0.5, &rumble(0.3, 900.0, 420.0, 0.5, 28))
                .done(0.6),
            Self::Full => mix()
                .add(0.0, 1.0, &voice(0.62, 138.0, 104.0, (520.0, 1050.0), 29))
                .add(0.5, 0.35, &strike(0.9, pitch(81.0), &BELL))
                .add(0.6, 0.35, &strike(1.0, pitch(86.0), &BELL))
                .done(0.6),
            Self::Beaten => mix()
                .add(0.0, 1.0, &rumble(0.4, 1500.0, 160.0, 0.04, 30))
                .add(0.0, 0.8, &glide(0.4, 240.0, 50.0, 8.0))
                .add(0.2, 0.3, &strike(0.2, 1240.0, &PORCELAIN))
                .add(0.31, 0.2, &strike(0.2, 1420.0, &PORCELAIN))
                .done(0.8),
            Self::Broken => shards(&PORCELAIN, 11, 0.5, 1500.0, 31)
                .add(0.0, 0.8, &rumble(0.2, 1800.0, 300.0, 0.03, 32))
                .done(0.75),

            Self::Hone => mix()
                .add(0.0, 0.8, &air(0.24, 3000.0, 7200.0, 0.25, 0.6, 33))
                .add(0.16, 0.35, &strike(0.6, 2790.0, &STEEL))
                .done(0.42),
            Self::Layer => mix()
                .add(0.0, 1.0, &glide(0.12, 240.0, 540.0, 14.0))
                .add(0.0, 0.4, &rumble(0.12, 700.0, 300.0, 0.1, 34))
                .done(0.5),
            Self::Splat => mix()
                .add(0.0, 1.0, &rumble(0.24, 1600.0, 260.0, 0.04, 35))
                .add(0.02, 0.6, &glide(0.16, 320.0, 90.0, 15.0))
                .add(0.12, 0.3, &grains(0.2, 120.0, 900.0, 36))
                .done(0.65),
            Self::Plate => mix()
                .add(0.0, 1.0, &strike(0.3, 1720.0, &PORCELAIN))
                .add(0.03, 0.4, &strike(0.25, 2260.0, &PORCELAIN))
                .done(0.42),
            Self::Crash => shards(&PORCELAIN, 30, 1.1, 1350.0, 37)
                .add(0.0, 1.2, &rumble(0.5, 2200.0, 200.0, 0.03, 38))
                .add(0.0, 1.0, &glide(0.35, 160.0, 42.0, 8.0))
                .done(0.95),
            Self::Heal => mix()
                .add(0.0, 0.8, &reed(0.7, pitch(62.0), 0.5))
                .add(0.06, 0.7, &reed(0.7, pitch(69.0), 0.45))
                .add(0.12, 0.7, &reed(0.8, pitch(74.0), 0.4))
                .done(0.36),
            Self::Good => tune(&GLASS, 0.4, 0.07, &[74.0, 81.0], 0.3),
            Self::Bad => mix()
                .add(0.0, 1.0, &reed(0.13, pitch(58.0), 0.8))
                .add(0.12, 1.0, &reed(0.2, pitch(55.0), 0.8))
                .done(0.36),
            Self::Tool => mix()
                .add(0.0, 1.0, &strike(0.1, 980.0, &WOOD))
                .add(0.06, 0.5, &strike(0.4, 1568.0, &STEEL))
                .done(0.3),

            Self::Turn => mix()
                .add(0.0, 1.0, &strike(1.3, 1174.7, &BELL))
                .add(0.0, 0.2, &strike(0.06, 700.0, &WOOD))
                .done(0.36),
            Self::Dinner => mix()
                .add(0.0, 1.0, &strike(2.4, 293.7, &BELL))
                .add(0.0, 0.5, &strike(2.0, 587.3, &BELL))
                .add(0.62, 0.9, &strike(2.4, 277.2, &BELL))
                .add(1.24, 1.0, &strike(2.8, 220.0, &BELL))
                .done(0.9),
            Self::Won => mix()
                .add(0.0, 0.9, &reed(0.16, pitch(74.0), 1.0))
                .add(0.15, 0.9, &reed(0.16, pitch(78.0), 1.0))
                .add(0.3, 0.9, &reed(0.16, pitch(81.0), 1.0))
                .add(0.45, 1.0, &reed(0.7, pitch(86.0), 1.0))
                .add(0.45, 0.6, &reed(0.7, pitch(78.0), 0.8))
                .add(0.45, 0.5, &strike(1.4, 1174.7, &BELL))
                .done(0.55),
            Self::Down => mix()
                .add(0.0, 0.9, &glide(0.9, 330.0, 70.0, 3.0))
                .add(0.75, 1.0, &strike(0.3, 110.0, &WOOD))
                .add(0.75, 0.9, &glide(0.4, 120.0, 40.0, 7.0))
                // A fork falls, and it takes its time.
                .add(1.0, 0.4, &strike(0.6, 1980.0, &STEEL))
                .add(1.26, 0.28, &strike(0.6, 2010.0, &STEEL))
                .add(1.42, 0.2, &strike(0.6, 1995.0, &STEEL))
                .add(1.51, 0.14, &strike(0.8, 2005.0, &STEEL))
                .done(0.8),
            Self::Rise => tune(&BELL, 1.3, 0.09, &[62.0, 69.0, 74.0, 78.0, 81.0, 86.0], 0.6),
            Self::Home => {
                tune(&COMB, 1.8, 0.3, &[74.0, 78.0, 81.0, 79.0, 78.0, 74.0, 76.0, 69.0, 74.0], 0.5)
            }
            Self::Feast => {
                let mut all = mix();
                let chords = [
                    (0.0, [74.0, 78.0, 81.0]),
                    (0.4, [76.0, 79.0, 83.0]),
                    (0.8, [78.0, 81.0, 86.0]),
                ];
                for (at, notes) in chords {
                    let seconds = if at > 0.7 { 1.6 } else { 0.36 };
                    for note in notes {
                        all = all.add(at, 0.8, &reed(seconds, pitch(note), 0.95));
                    }
                }
                all.add(0.8, 0.6, &strike(2.0, 1174.7, &BELL))
                    .add(1.2, 0.5, &strike(2.0, 1480.0, &BELL))
                    .add(1.6, 0.5, &strike(2.2, 1760.0, &BELL))
                    .done(0.65)
            }
        }
    }
}
