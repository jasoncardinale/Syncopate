use std::{
    f32::consts::TAU,
    io, thread,
    time::{Duration, Instant},
};

use ringbuf::{
    HeapRb,
    traits::{Observer, Producer, Split},
};

use crate::{
    audio::packet::{PACKET_BYTES, Packet, SAMPLES_PER_PACKET},
    network,
};

mod device;
mod packet;

const SAMPLE_RATE: u32 = 48_000;
const FREQUENCY: f32 = 440.0;
const AMPLITUDE: f32 = 0.1;
const TONE_DURATION_SECONDS: u32 = 3;

// The number of packets to buffer while receiving audio
const QUEUE_CAPACITY_PACKETS: usize = 16;

pub fn send(peer: &str) -> io::Result<()> {
    let socket = network::sender(peer)?;

    // 48,000 samples/sec divided by 128 samples/packet = 375 packets/sec
    let packets_per_second = SAMPLE_RATE / SAMPLES_PER_PACKET as u32;
    let packet_time = Duration::from_secs(1) / packets_per_second;
    let mut next_send = Instant::now();

    let mut phase = 0.0;

    let total_packets = TONE_DURATION_SECONDS * packets_per_second;

    for sequence in 0..total_packets {
        let mut samples = [0; SAMPLES_PER_PACKET];

        // Same sine calculation as in sine.rs, but this time we fill a packet
        for pcm in &mut samples {
            let sample = (TAU * phase).sin() * AMPLITUDE;
            *pcm = device::quantize(sample);

            phase += FREQUENCY / SAMPLE_RATE as f32;
            phase = phase.fract();
        }

        let packet = Packet { sequence, samples };
        socket.send(&packet.encode())?;

        // Wait until it is time to send the next packet
        next_send += packet_time;
        thread::sleep(next_send.saturating_duration_since(Instant::now()));
    }

    Ok(())
}
