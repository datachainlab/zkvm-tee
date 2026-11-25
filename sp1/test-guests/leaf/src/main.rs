//! An honest leaf: reads a nonempty message and commits `message || fnv1a64(message)`.
#![no_main]
sp1_zkvm::entrypoint!(main);

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn main() {
    let message = sp1_zkvm::io::read_vec();
    assert!(!message.is_empty(), "empty message");
    sp1_zkvm::io::commit_slice(&message);
    sp1_zkvm::io::commit_slice(&fnv1a64(&message).to_le_bytes());
}
