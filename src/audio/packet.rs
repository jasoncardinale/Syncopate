use cpal::Sample;

pub const SAMPLES_PER_PACKET: usize = 128;

// The sequence number takes 4 bytes, and each sample takes 2 bytes = 260 bytes of UDP payload
pub const PACKET_BYTES: usize = 4 + 2 * SAMPLES_PER_PACKET;

pub struct Packet {
    // The sender numbers its packets 0, 1, 2, ... in the order it generates them.
    pub sequence: u32,
    pub samples: [i16; SAMPLES_PER_PACKET],
}

impl Packet {
    // Produce the bytes we'll pass to the socket
    pub fn encode(&self) -> [u8; PACKET_BYTES] {
        let mut bytes = [0; PACKET_BYTES];

        // The first four bytes hold the sequence number
        // Big-endian means the most significant byte comes first
        bytes[..4].copy_from_slice(&self.sequence.to_be_bytes());

        // Each pair of bytes holds one 16-bit sample
        for (sample, pair) in self.samples.iter().zip(bytes[4..].chunks_exact_mut(2)) {
            pair.copy_from_slice(&sample.to_be_bytes());
        }

        bytes
    }

    // Reconstruct a packet from the received bytes
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        // from_be_bytes expects an array of 4 bytes
        // try_into() converts the slice of bytes to an array of 4 bytes
        let sequence = u32::from_be_bytes(bytes[..4].try_into().ok()?);
        let mut samples = [0; SAMPLES_PER_PACKET];

        // Walk through the bytes, converting each pair to a 16-bit sample
        for (sample, pair) in samples.iter_mut().zip(bytes[4..].chunks_exact(2)) {
            *sample = i16::from_be_bytes(pair.try_into().ok()?);
        }

        Some(Self { sequence, samples })
    }
}
