//! The microphone, as mono 16 kHz chunks.

use std::sync::mpsc::{Receiver, Sender, channel};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, ErrorKind, FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use yapadoo_core::SAMPLE_RATE;

/// Why there is no sound.
#[derive(Debug)]
pub enum Problem {
    Missing,
    /// The system doesn't let Yapadoo use it.
    Blocked,
    Other(String),
}

/// Records until dropped.
pub struct Microphone {
    _stream: Stream,
}

impl Microphone {
    /// The receiver ends when the microphone is dropped or unplugged.
    pub fn open() -> Result<(Self, Receiver<Vec<f32>>), Problem> {
        let device = cpal::default_host().default_input_device().ok_or(Problem::Missing)?;
        let config = device.default_input_config().map_err(describe)?;
        let format = config.sample_format();
        let config: StreamConfig = config.into();
        let (tx, rx) = channel();
        let stream = match format {
            SampleFormat::F32 => build::<f32>(&device, config, tx),
            SampleFormat::I16 => build::<i16>(&device, config, tx),
            SampleFormat::I32 => build::<i32>(&device, config, tx),
            SampleFormat::U8 => build::<u8>(&device, config, tx),
            SampleFormat::U16 => build::<u16>(&device, config, tx),
            other => return Err(Problem::Other(format!("Yapadoo can’t use this microphone ({other})"))),
        }
        .map_err(describe)?;
        stream.play().map_err(describe)?;
        Ok((Self { _stream: stream }, rx))
    }
}

fn build<T>(device: &Device, config: StreamConfig, tx: Sender<Vec<f32>>) -> Result<Stream, cpal::Error>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels);
    let mut resampler = Resampler::new(config.sample_rate, SAMPLE_RATE);
    device.build_input_stream(
        config,
        move |data: &[T], _: &_| {
            let mono: Vec<f32> = data
                .chunks_exact(channels)
                .map(|frame| frame.iter().map(|&s| s.to_sample::<f32>()).sum::<f32>() / channels as f32)
                .collect();
            // Fails only after the dictation ended, when nobody needs the audio.
            let _ = tx.send(resampler.push(&mono));
        },
        |error| eprintln!("microphone: {error}"),
        None,
    )
}

fn describe(error: cpal::Error) -> Problem {
    match error.kind() {
        ErrorKind::PermissionDenied => Problem::Blocked,
        ErrorKind::DeviceBusy => Problem::Other("Another app is using the microphone".into()),
        _ => {
            eprintln!("microphone: {error}");
            Problem::Other("The microphone didn’t start".into())
        }
    }
}

/// Changes the sample rate of a stream with a windowed-sinc filter, so that speech isn't muddied by aliasing.
struct Resampler {
    /// Output samples per `down` input samples, in lowest terms.
    up: usize,
    down: usize,
    /// One filter for each position an output sample can have between two input samples.
    filters: Vec<Vec<f32>>,
    /// Input still needed, starting `filter length` samples before the next output.
    buffer: Vec<f32>,
    /// Position of the next output after the start of `buffer`, in 1/`up` input samples.
    position: usize,
}

/// Filter reach on each side, in periods of the lower of the two rates.
const REACH: usize = 16;

impl Resampler {
    fn new(from: u32, to: u32) -> Self {
        let divisor = gcd(from, to);
        let (up, down) = ((to / divisor) as usize, (from / divisor) as usize);
        // Below 1 when slowing down: remove what the lower rate can't hold.
        let cutoff = (f64::from(to) / f64::from(from)).min(1.0) * 0.95;
        let half = (REACH as f64 / cutoff).ceil() as usize;
        let filters = (0..up)
            .map(|phase| {
                let taps: Vec<f64> = (0..2 * half)
                    .map(|i| {
                        let x = i as f64 - (half - 1) as f64 - phase as f64 / up as f64;
                        let window = 0.5 + 0.5 * (std::f64::consts::PI * x / half as f64).cos();
                        sinc(x * cutoff) * window
                    })
                    .collect();
                let sum: f64 = taps.iter().sum();
                taps.iter().map(|t| (t / sum) as f32).collect()
            })
            .collect();
        Self {
            up,
            down,
            filters,
            buffer: vec![0.0; half - 1],
            position: 0,
        }
    }

    fn push(&mut self, input: &[f32]) -> Vec<f32> {
        if self.up == self.down {
            return input.to_vec();
        }
        self.buffer.extend_from_slice(input);
        let mut output = Vec::with_capacity(input.len() * self.up / self.down + 1);
        loop {
            let (start, phase) = (self.position / self.up, self.position % self.up);
            let filter = &self.filters[phase];
            let Some(window) = self.buffer.get(start..start + filter.len()) else {
                let used = start.min(self.buffer.len());
                self.buffer.drain(..used);
                self.position -= used * self.up;
                return output;
            };
            output.push(window.iter().zip(filter).map(|(a, b)| a * b).sum());
            self.position += self.down;
        }
    }
}

fn sinc(x: f64) -> f64 {
    let x = x * std::f64::consts::PI;
    if x.abs() < 1e-9 { 1.0 } else { x.sin() / x }
}

fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { gcd(b, a % b) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f32, rate: u32) -> Vec<f32> {
        (0..rate)
            .map(|i| (2.0 * std::f32::consts::PI * hz * i as f32 / rate as f32).sin())
            .collect()
    }

    /// Resamples in uneven chunks, the way microphones deliver audio.
    fn resample(input: &[f32], from: u32) -> Vec<f32> {
        let mut resampler = Resampler::new(from, 16_000);
        input.chunks(441).flat_map(|chunk| resampler.push(chunk)).collect()
    }

    #[test]
    fn keeps_speech_frequencies_exactly_in_place() {
        for rate in [8_000, 16_000, 44_100, 48_000, 96_000] {
            let output = resample(&tone(440.0, rate), rate);
            assert!((15_900..=16_000).contains(&output.len()), "{rate}: {}", output.len());
            let expected = tone(440.0, 16_000);
            for i in 200..output.len() - 200 {
                assert!((output[i] - expected[i]).abs() < 0.01, "{rate} at {i}");
            }
        }
    }

    #[test]
    fn removes_what_would_alias() {
        let output = resample(&tone(12_000.0, 48_000), 48_000);
        let loudest = output[200..].iter().fold(0f32, |max, s| max.max(s.abs()));
        assert!(loudest < 0.01, "{loudest}");
    }
}
