use tiny_keccak::{Hasher, Keccak};

/// Keccak-256 of the concatenation of `parts`, as Solidity `keccak256(abi.encodePacked(..))`.
#[must_use]
pub fn keccak256(parts: &[&[u8]]) -> [u8; 32] {
    let mut hasher = Keccak::v256();
    for part in parts {
        hasher.update(part);
    }
    let mut out = [0_u8; 32];
    hasher.finalize(&mut out);
    out
}

/// `keccak256(label)`: the 32-byte domain separator of a zkvm-tee label (see [`crate::labels`]).
#[must_use]
pub fn domain(label: &str) -> [u8; 32] {
    keccak256(&[label.as_bytes()])
}
