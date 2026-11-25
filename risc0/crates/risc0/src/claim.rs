//! The claim a zkvm-tee receipt signs for a RISC Zero execution.
//!
//! A receipt signs only RISC Zero's `ok` claim, `ReceiptClaim::ok(image_id, journal)`: halted with
//! exit code 0, with no input, a zero final state, and an output of the journal and no
//! assumptions. Its digest depends on the image ID and the journal's SHA-256 alone, so this module
//! computes it from the two in RISC Zero's form of a struct's digest, without RISC Zero's crates.
//! The RISC Zero workspace's tests compare it with the pinned release's
//! `ReceiptClaim::ok(..).digest()`, and the contract tests with Solidity's
//! `ReceiptClaimLib.ok(..).digest()`, on the vectors of `contracts/test/fixtures/risc0-ok-claims.json`.
use sha2::{Digest as _, Sha256};
use zkvm_tee_types::Digest;

/// `sha256(journal)`, the journal digest `IRiscZeroVerifier.verify` takes.
#[must_use]
pub fn journal_digest(journal: &[u8]) -> Digest {
    Digest::from(<[u8; 32]>::from(Sha256::digest(journal)))
}

/// Digest of `ReceiptClaim::ok(image_id, journal)` from the journal digest: the only claim a
/// zkvm-tee receipt signs, and Solidity `ReceiptClaimLib.ok(imageId, journalDigest).digest()`.
#[must_use]
pub fn ok_claim_digest(image_id: Digest, journal_digest: Digest) -> Digest {
    const ZERO: [u8; 32] = [0; 32];
    // `SystemState { pc: 0, merkle_root: 0 }`, the final state.
    let post = tagged_struct("risc0.SystemState", &[&ZERO], &[0]);
    // The journal by its digest, and no assumptions, whose digest is zero.
    let output = tagged_struct("risc0.Output", &[journal_digest.as_bytes(), &ZERO], &[]);
    // No input (zero), the image ID as the initial state, the final state and the output; the
    // exit code `Halted(0)` as its system and user parts.
    Digest::from(tagged_struct(
        "risc0.ReceiptClaim",
        &[&ZERO, image_id.as_bytes(), &post, &output],
        &[0, 0],
    ))
}

/// RISC Zero's digest of a struct: `sha256(sha256(tag) || down || data || down's count)`, each
/// word of `data` in 4 bytes and the count in 2, little-endian.
fn tagged_struct(tag: &str, down: &[&[u8; 32]], data: &[u32]) -> [u8; 32] {
    let count = u16::try_from(down.len()).expect("a struct of fewer than 2^16 digests");
    let mut sha = Sha256::new();
    sha.update(Sha256::digest(tag.as_bytes()));
    for digest in down {
        sha.update(digest);
    }
    for word in data {
        sha.update(word.to_le_bytes());
    }
    sha.update(count.to_le_bytes());
    <[u8; 32]>::from(sha.finalize())
}
