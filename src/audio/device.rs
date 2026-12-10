use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use ringbuf::{
    HeapCons, HeapProd,
    traits::{Consumer, Producer},
};

use crate::audio::{
    SAMPLE_RATE,
    packet::{Packet, SAMPLES_PER_PACKET},
};

const INSTRUMENT_CHANNEL: usize = 0;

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
                    let sample_i16 = reader.try_pop().unwrap_or(0);

                    // Convert from i16 back to f32
                    let sample = sample_i16 as f32 / 32768.0;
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

pub fn capture(mut writer: HeapProd<Packet>) -> cpal::Stream {
    let device = cpal::default_host()
        .default_input_device()
        .expect("No audio input deivce");

    let mut config = device
        .default_input_config()
        .expect("No input config")
        .config();

    config.sample_rate = SAMPLE_RATE;
    let channels = config.channels as usize;

    // The input device sends samples in batches but our packets need exactly 128 samples
    // Buffer samples in this array and copy them into packets when we have enough
    let mut samples = [0i16; SAMPLES_PER_PACKET];
    let mut filled = 0;
    let mut sequence = 0u32;

    let stream = device
        .build_input_stream(
            config,
            move |input: &[f32], _| {
                // Each frame contains one sample from every input channel
                for frame in input.chunks_exact(channels) {
                    samples[filled] = quantize(frame[INSTRUMENT_CHANNEL]);
                    filled += 1;

                    if filled == SAMPLES_PER_PACKET {
                        let packet = Packet { sequence, samples };

                        // Hand the packet to the network loop, drop the packet if the queue is full
                        let _ = writer.try_push(packet);

                        // Count dropped packets to keep a visible gap
                        sequence = sequence.wrapping_add(1);
                        filled = 0;
                    }
                }
            },
            |err| eprintln!("Audio input error: {err}"),
            None,
        )
        .expect("Could not open input");

    stream.play().expect("Could not capture");
    eprintln!("Capturing {device}, input {}", INSTRUMENT_CHANNEL + 1);
    stream
}
