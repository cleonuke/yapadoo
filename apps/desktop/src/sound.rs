//! The short sounds when listening starts and stops.

use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, StreamConfig};

#[derive(Clone, Copy)]
pub enum Sound {
    Start,
    Stop,
}

/// Plays in the background. Not hearing it is no reason to stop anything.
pub fn play(sound: Sound) {
    std::thread::spawn(move || {
        let _ = play_now(sound);
    });
}

fn play_now(sound: Sound) -> Option<()> {
    let device = cpal::default_host().default_output_device()?;
    let config = device.default_output_config().ok()?;
    if config.sample_format() != SampleFormat::F32 {
        return None;
    }
    let config: StreamConfig = config.into();
    let (rate, channels) = (config.sample_rate as f32, usize::from(config.channels));
    let mut n = 0;
    let stream = device
        .build_output_stream(
            config,
            move |data: &mut [f32], _: &_| {
                for frame in data.chunks_exact_mut(channels) {
                    frame.fill(sample(sound, n as f32 / rate));
                    n += 1;
                }
            },
            |_| {},
            None,
        )
        .ok()?;
    stream.play().ok()?;
    std::thread::sleep(Duration::from_millis(350));
    Some(())
}

/// Two soft notes, up for start and down for stop.
fn sample(sound: Sound, at: f32) -> f32 {
    const NOTE: f32 = 0.07;
    let (first, second) = match sound {
        Sound::Start => (523.25, 783.99),
        Sound::Stop => (783.99, 523.25),
    };
    let (pitch, at) = if at < NOTE { (first, at) } else { (second, at - NOTE) };
    let fade_in = (at / 0.004).min(1.0);
    let fade_out = (-at / 0.03).exp();
    0.12 * fade_in * fade_out * (std::f32::consts::TAU * pitch * at).sin()
}
