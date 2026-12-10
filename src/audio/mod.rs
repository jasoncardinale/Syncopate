use std::{
    f32::consts::TAU,
    io, thread,
    time::{Duration, Instant},
};

use ringbuf::{
    HeapRb,
    traits::{Consumer, Observer, Producer, Split},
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

pub fn send(address: &str) -> io::Result<()> {
    let socket = network::sender(address)?;

    // 48,000 samples/sec divided by 128 samples/packet = 375 packets/sec
    let packets_per_second = SAMPLE_RATE / SAMPLES_PER_PACKET as u32;
    let packet_time = Duration::from_secs(1) / packets_per_second;
    let mut next_send = Instant::now();

    let mut phase = 0.0;

    let total_packets = TONE_DURATION_SECONDS * packets_per_second;

    for sequence in 0..total_packets {
        let mut samples = [0; SAMPLES_PER_PACKET];

        // Same sine calculation as in sine.rs, but this time we fill a packet
        for sample_slot in &mut samples {
            let sample = (TAU * phase).sin() * AMPLITUDE;
            *sample_slot = device::quantize(sample);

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

pub fn send_instrument(address: &str) -> io::Result<()> {
    let socket = network::sender(address)?;

    // We implemented capture() such that it writes complete packets
    // so we can now loop through and send
    let queue = HeapRb::<Packet>::new(QUEUE_CAPACITY_PACKETS);
    let (writer, mut reader) = queue.split();
    let _stream = device::capture(writer);

    loop {
        if let Some(packet) = reader.try_pop() {
            socket.send(&packet.encode())?;
        } else {
            // Wait for packet
            thread::sleep(std::time::Duration::from_micros(100));
        }
    }
}

pub fn receive(address: &str) -> io::Result<()> {
    let socket = network::receiver(address)?;

    let queue = HeapRb::<i16>::new(QUEUE_CAPACITY_PACKETS * SAMPLES_PER_PACKET);
    let (mut writer, reader) = queue.split();

    // Start playback and hold stream open with a variable reference
    let _stream = device::play(reader);

    let mut bytes = [0u8; 65_535];
    loop {
        // Wait for a single UDP datagram
        let (size, _) = socket.recv_from(&mut bytes)?;

        // Skip if queue can't fit the packet or the packet is malformed
        if size != PACKET_BYTES || writer.vacant_len() < SAMPLES_PER_PACKET {
            continue;
        }

        if let Some(packet) = Packet::decode(&bytes[..size]) {
            writer.push_slice(&packet.samples);
        }
    }
}
