//! All sound of À la Carnage, made from numbers when the game starts.
//!
//! The crate has no dependencies and no audio files. The effects imitate what a kitchen has:
//! iron, lids, blades, porcelain, wood, steam and fire. The music is an original waltz for
//! accordion, plucked strings, pots and a tuba.

mod music;
mod sfx;
mod synth;

pub use music::{BARS, Stem, StemRenderer, bar_samples};
pub use sfx::Sfx;

use synth::{Filter, Noise, samples};

/// Samples per second of everything that the crate returns.
pub const SAMPLE_RATE: u32 = 32_000;

/// The echo of a room with tiles, for a convolution reverb: left side and right side.
pub fn room() -> [Vec<f32>; 2] {
    [23, 77].map(|seed| {
        let count = samples(1.1);
        let mut noise = Noise::new(seed);
        let mut filter = Filter::default();
        let mut out: Vec<f32> = (0..count)
            .map(|index| {
                let along = index as f32 / count as f32;
                // Tiles keep the high notes longer than a carpet would.
                let hertz = 7000.0 * 0.22_f32.powf(along);
                let fade = (-6.8 * along).exp() * (1.0 - along);
                filter.step(noise.next(), hertz, 1.4).0 * fade
            })
            .collect();
        // The nearest walls answer on their own.
        for (delay, loudness) in [(0.007, 0.65), (0.013, 0.5), (0.022, 0.4)] {
            let at = samples(delay * noise.between(0.9, 1.1));
            out[at] += loudness;
        }
        out
    })
}
