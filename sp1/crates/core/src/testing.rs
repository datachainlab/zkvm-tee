//! What this crate's tests share.
use sha2::{Digest as _, Sha256};
use zkvm_tee_sp1::KOALABEAR_PRIME;

/// A digest's bytes as its little-endian words.
pub(crate) fn le_words(bytes: [u8; 32]) -> [u32; 8] {
    core::array::from_fn(|i| u32::from_le_bytes(bytes[4 * i..4 * i + 4].try_into().unwrap()))
}

/// A test chain step. Like a release's, it depends on the order of the children and on how
/// often each appears, and its words are `KoalaBear` elements.
pub(crate) fn step(
    digest: [u32; 8],
    vk_words: [u32; 8],
    public_values_digest: [u8; 32],
) -> [u32; 8] {
    let mut hasher = Sha256::new();
    for word in digest.iter().chain(&vk_words) {
        hasher.update(word.to_le_bytes());
    }
    hasher.update(public_values_digest);
    le_words(hasher.finalize().into()).map(|word| word % KOALABEAR_PRIME)
}
