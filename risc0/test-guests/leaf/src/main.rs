//! Leaf Guest: a keyed predicate that uses the keccak accelerator.
//!
//! Input is `secret32 || message`. The message must be non-empty. The 32-byte journal is
//! `keccak256(keccak256(secret) || message)`, so the journal does not reveal the secret.
//! Keccak runs on the RISC Zero accelerator, so every execution records a keccak root
//! assumption that the executor closes itself.
#![no_main]
use risc0_zkvm::guest::env;
use std::io::Read;
use tiny_keccak::{Hasher, Keccak};
risc0_zkvm::guest::entry!(main);

fn keccak(parts: &[&[u8]]) -> [u8; 32] {
    let mut hasher = Keccak::v256();
    for part in parts {
        hasher.update(part);
    }
    let mut out = [0_u8; 32];
    hasher.finalize(&mut out);
    out
}

fn main() {
    let mut input = Vec::new();
    env::stdin().read_to_end(&mut input).expect("leaf input");
    assert!(input.len() > 32, "secret and non-empty message");
    let (secret, message) = input.split_at(32);
    env::commit_slice(&keccak(&[&keccak(&[secret]), message]));
}
