use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use ringbuf::{HeapCons, traits::Consumer};

use crate::audio::SAMPLE_RATE;

// The sine calculation from examples/sine.rs produced an amplitude of float between -0.1 and 0.1
// Our packet carries signed 16-bit ints, so we need to quantize the sample to fit within that range
// We do that by scaling then rounding
pub fn quantize(sample: f32) -> i16 {
    (sample * 32768.0).round() as i16
}

pub fn play(mut reader: HeapCons<i16>) -> cpal::Stream {
    let device = cpal::default_host()
        .default_output_device()
        .expect("No audio output deivce");

    let mut config = device
        .default_output_config()
        .expect("No output config")
        .config();
    config.sample_rate = SAMPLE_RATE;
    let channels = config.channels as usize;

    let stream = device
        .build_output_stream(
            config,
            // move gives ownership of reader to the stream callback
            move |output: &mut [f32], _| {
                for frame in output.chunks_mut(channels) {
                    // We take one mono sample for simplicity
                    let pcm = reader.try_pop().unwrap_or(0);

                    // Convert from i16 back to f32
                    let sample = pcm as f32 / 32768.0;
                    frame.fill(sample);
                }
            },
            |err| eprintln!("{err}"),
            None,
        )
        .expect("Could not play");

    stream.play().expect("Could not play");
    stream
}
