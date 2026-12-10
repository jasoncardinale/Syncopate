use std::{f32::consts::TAU, time::Duration};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

const SAMPLE_RATE: u32 = 48_000;
const FREQUENCY: f32 = 440.0;
const AMPLITUDE: f32 = 0.1;

fn main() {
    // Get the computer's default audio output device
    let host = cpal::default_host();
    let device = host.default_output_device().unwrap();

    // Get the device's default configuration
    let supported = device.default_output_config().unwrap();

    let mut config = supported.config();
    config.sample_rate = SAMPLE_RATE;

    let channels = config.channels as usize;

    // Position within the current sine wave cycle (0.0 to 1.0)
    let mut phase = 0.0;

    let stream = device
        .build_output_stream(
            config,
            // Called whenever the audio device needs more samples
            move |samples: &mut [f32], _| {
                // Each frame contains one sample per audio channel
                for frame in samples.chunks_mut(channels) {
                    // Calculate the amplitude at our current position within the sine wave
                    let sample = (TAU * phase).sin() * AMPLITUDE;

                    // Play the same sample through every channel
                    // Right now we calculate this sample right here, but what if it came from another computer?
                    frame.fill(sample);

                    //Advance through the wave by a fraction of a cycle
                    phase += FREQUENCY / SAMPLE_RATE as f32;

                    // Wrap around to 0.0 when we reach the end of the cycle
                    phase = phase.fract();
                }
            },
            |err| eprintln!("{err}"),
            None,
        )
        .unwrap();

    // Start audio playback
    stream.play().unwrap();

    std::thread::sleep(Duration::from_secs(3));
}
