pub const SAMPLES_PER_PACKET: usize = 128;

// The sequence number takes 4 bytes, and each sample takes 2 bytes = 260 bytes of UDP payload
pub const PACKET_BYTES: usize = 4 + 2 * SAMPLES_PER_PACKET;

pub struct Packet {
    // The sender numbers its packets 0, 1, 2, ... in the order it generates them.
    pub sequence: u32,
    pub samples: [i16; SAMPLES_PER_PACKET],
}

impl Packet {
    pub fn encode(&self) -> [u8; PACKET_BYTES] {
        let mut bytes = [0; PACKET_BYTES];

        // The first four bytes hold the sequence number
        // Big-endian means the most significant byte comes first
        bytes[..4].copy_from_slice(&self.sequence.to_be_bytes());

        let pairs = bytes[4..].chunks_exact_mut(2);
        for (sample, pair) in self.sam
    }
}
