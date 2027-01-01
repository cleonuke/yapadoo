//! Makes up for quiet microphones, which the recognizer hears little or nothing from.

/// 20 ms.
const FRAME: usize = crate::SAMPLE_RATE as usize / 50;
/// A click is loud but short, so this many frames have to be as loud.
const FRAMES: usize = 10;
/// Peak from which speech is loud enough as it is.
const ENOUGH: f32 = 0.1;
/// Peak to raise quiet speech to.
const NORMAL: f32 = 0.7;
/// Peak below which there is only the noise of the microphone itself.
const SILENCE: f32 = 0.0005;

/// How loud the loudest part of a recording is.
#[derive(Default)]
pub(crate) struct Loudness {
    /// The peaks of the loudest frames, loudest first.
    loudest: Vec<f32>,
    /// Of the frame that isn't complete yet.
    peak: f32,
    heard: usize,
}

impl Loudness {
    pub fn hear(&mut self, samples: &[f32]) {
        for sample in samples {
            self.peak = self.peak.max(sample.abs());
            self.heard += 1;
            if self.heard == FRAME {
                let place = self.loudest.partition_point(|peak| *peak >= self.peak);
                self.loudest.insert(place, self.peak);
                self.loudest.truncate(FRAMES);
                (self.peak, self.heard) = (0.0, 0);
            }
        }
    }

    fn level(&self) -> f32 {
        self.loudest.get(FRAMES - 1).copied().unwrap_or(0.0)
    }

    pub fn is_enough(&self) -> bool {
        self.level() >= ENOUGH
    }

    /// Raises everything that was heard to a normal level, if it was too quiet.
    pub fn raise(&self, samples: &mut [f32]) {
        let level = self.level();
        if (SILENCE..ENOUGH).contains(&level) {
            for sample in samples {
                *sample = (*sample * NORMAL / level).clamp(-1.0, 1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raised(samples: &[f32]) -> f32 {
        let mut loudness = Loudness::default();
        // In uneven pieces, as microphones deliver them.
        samples.chunks(333).for_each(|chunk| loudness.hear(chunk));
        let mut samples = samples.to_vec();
        loudness.raise(&mut samples);
        samples[samples.len() - 1]
    }

    #[test]
    fn raises_only_what_is_too_quiet() {
        assert!((raised(&[0.002; 16_000]) - 0.7).abs() < 1e-4);
        assert_eq!(raised(&[0.2; 16_000]), 0.2);
        assert_eq!(raised(&[0.0001; 16_000]), 0.0001);
        assert_eq!(raised(&[0.002; 100]), 0.002);
    }

    #[test]
    fn a_click_does_not_hide_that_speech_is_quiet() {
        let mut samples = [0.002; 16_000];
        samples[..100].fill(0.9);
        assert!((raised(&samples) - 0.7).abs() < 1e-4);
    }
}
