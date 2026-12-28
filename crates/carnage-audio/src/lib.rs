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

#[cfg(test)]
mod tests {
    use super::*;

    fn loudest(samples: &[f32]) -> f32 {
        samples.iter().fold(0.0, |most, sample| most.max(sample.abs()))
    }

    #[test]
    fn every_effect_can_be_heard_and_none_is_too_loud() {
        for sound in Sfx::ALL {
            let samples = sound.render();
            let peak = loudest(&samples);
            assert!(samples.iter().all(|sample| sample.is_finite()), "{sound:?} is broken");
            assert!((0.1..=0.96).contains(&peak), "{sound:?} has a peak of {peak}");
            let seconds = samples.len() as f32 / SAMPLE_RATE as f32;
            assert!(seconds < 4.5, "{sound:?} takes {seconds} seconds");
            assert!(samples.last().is_some_and(|last| last.abs() < 0.001), "{sound:?} clicks");
        }
    }

    #[test]
    fn the_layers_loop_without_a_seam_and_leave_room_for_each_other() {
        let mut most = vec![0.0_f32; bar_samples() * BARS];
        for stem in Stem::ALL {
            let mut renderer = StemRenderer::new(stem);
            let mut all = Vec::with_capacity(most.len());
            while let Some(bar) = renderer.next_bar() {
                assert_eq!(bar.len(), bar_samples());
                all.extend(bar);
            }
            assert_eq!(all.len(), most.len());
            assert!(all.iter().all(|sample| sample.is_finite()));
            let peak = loudest(&all);
            assert!(peak > 0.05, "nobody hears {stem:?}");
            // The seam may not jump farther than the music does anywhere else.
            let steepest = all.windows(2).map(|pair| (pair[1] - pair[0]).abs()).fold(0.0, f32::max);
            let seam = (all[0] - all[all.len() - 1]).abs();
            assert!(seam <= steepest, "{stem:?} clicks: {seam} at the seam, {steepest} inside");
            for (sum, sample) in most.iter_mut().zip(&all) {
                *sum += sample.abs();
            }
        }
        let peak = loudest(&most);
        assert!(peak < 2.2, "all layers together reach {peak}, too much for the limiter");
    }
}
