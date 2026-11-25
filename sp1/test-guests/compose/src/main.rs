//! Composition: reads children `(vk_digest, public_values)`, verifies each with
//! `verify_sp1_proof(vk_digest, sha256(public_values))` in order, and commits how many it verified
//! and the SHA-256 of the children's public values, concatenated. The executor's
//! `VERIFY_SP1_PROOF` does nothing; only the deferred-proofs digest committed at halt records what
//! the Guest verified.
#![no_main]
sp1_zkvm::entrypoint!(main);

use sha2::{Digest, Sha256};

fn main() {
    let vks = sp1_zkvm::io::read::<Vec<[u32; 8]>>();
    let public_values = sp1_zkvm::io::read::<Vec<Vec<u8>>>();
    assert_eq!(vks.len(), public_values.len(), "one vk per child");
    let mut all = Sha256::new();
    for (vk, values) in vks.iter().zip(&public_values) {
        let digest: [u8; 32] = Sha256::digest(values).into();
        sp1_zkvm::lib::verify::verify_sp1_proof(vk, &digest);
        all.update(values);
    }
    sp1_zkvm::io::commit(&u32::try_from(vks.len()).expect("fewer than 2^32 children"));
    let all: [u8; 32] = all.finalize().into();
    sp1_zkvm::io::commit_slice(&all);
}
