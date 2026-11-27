//! Inputs and expected public values of SP1's test Guests (`sp1/test-guests/`), and the models of
//! zkvm-tee's SP1 verifier contracts ([`model`]), shared by tests and the differential tool. Not
//! part of the library.
//!
//! Build the Guests first:
//! `cargo run --manifest-path sp1/test-guests/builder/Cargo.toml --locked --release`.
//! `ZKVM_TEE_SP1_TEST_GUESTS` overrides the default `target/sp1-test-guests`.
use sha2::{Digest as _, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};
use zkvm_tee_sp1::Execution;

pub mod model;

pub const LEAF: &str = "zkvm-tee-sp1-test-leaf";
pub const BYPASS: &str = "zkvm-tee-sp1-test-bypass";
pub const COMPOSE: &str = "zkvm-tee-sp1-test-compose";
pub const PROBE: &str = "zkvm-tee-sp1-test-probe";

#[must_use]
pub fn guest_dir() -> PathBuf {
    std::env::var_os("ZKVM_TEE_SP1_TEST_GUESTS").map_or_else(
        || {
            PathBuf::from(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../target/sp1-test-guests"
            ))
        },
        PathBuf::from,
    )
}

/// The ELF next to its build record, if its SHA-256 is the record's. The record's path is where
/// the builder wrote it; reading the ELF from `dir` lets a copy of the directory be used on
/// another machine, such as a GPU host for the differential tool.
fn load(dir: &Path, name: &str) -> Arc<[u8]> {
    let record: serde_json::Value = serde_json::from_slice(
        &fs::read(dir.join(format!("{name}.json"))).expect("test Guest build record"),
    )
    .expect("build record JSON");
    assert_eq!(record["schema"], 1, "build record schema");
    assert_eq!(record["name"], name, "build record name");
    let elf = fs::read(dir.join(format!("{name}.elf"))).expect("Guest ELF");
    assert_eq!(
        format!("{:x}", Sha256::digest(&elf)),
        record["elf"]["sha256"].as_str().expect("ELF digest"),
        "{name}: stale build record"
    );
    elf.into()
}

/// The four test Guests' ELFs.
#[derive(Clone, Debug)]
pub struct Guests {
    pub leaf: Arc<[u8]>,
    pub bypass: Arc<[u8]>,
    pub compose: Arc<[u8]>,
    pub probe: Arc<[u8]>,
}

impl Guests {
    /// # Panics
    /// If a build record is missing or stale.
    #[must_use]
    pub fn load() -> Self {
        let dir = guest_dir();
        Self {
            leaf: load(&dir, LEAF),
            bypass: load(&dir, BYPASS),
            compose: load(&dir, COMPOSE),
            probe: load(&dir, PROBE),
        }
    }
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash: u64, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

// Leaf: one buffer, a nonempty `message` -> `message || fnv1a64(message)`.

#[must_use]
pub fn leaf_stdin(message: &[u8]) -> Vec<Vec<u8>> {
    vec![message.to_vec()]
}

#[must_use]
pub fn leaf_values(message: &[u8]) -> Vec<u8> {
    [message, &fnv1a64(message).to_le_bytes()].concat()
}

#[must_use]
pub fn leaf(guests: &Guests, label: &str, message: &[u8]) -> Execution {
    Execution::new(label, Arc::clone(&guests.leaf), leaf_stdin(message))
}

/// What the bypass Guest does; see `sp1/test-guests/bypass`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Bypass {
    /// Commits the message, honestly.
    Honest = 0,
    /// Commits the message, then panics (exit code 1).
    Panic = 1,
    /// Commits the message, then writes to the public-values descriptor without the hasher.
    RawWrite = 2,
    /// Commits the message, then commits more in unconstrained mode.
    Unconstrained = 3,
    /// Commits the message, then commits word 0 again with another value.
    Recommit = 4,
    /// Commits the empty public values' digest and halts without the deferred-proofs digest.
    NoDeferred = 5,
    /// Loops without reading memory.
    Loop = 6,
}

#[must_use]
pub fn bypass_stdin(mode: Bypass, message: &[u8]) -> Vec<Vec<u8>> {
    vec![[&[mode as u8][..], message].concat()]
}

/// What the probe Guest does to the executor's memory; see `sp1/test-guests/probe`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Probe {
    /// Writes every word of this many bytes.
    Fill(u64),
    /// Writes one word in each of this many 2 MiB regions, each of which the executor holds in
    /// a page of its own.
    Scatter(u64),
}

impl Probe {
    fn parts(self) -> (u8, u64) {
        match self {
            Self::Fill(bytes) => (0, bytes),
            Self::Scatter(regions) => (1, regions),
        }
    }

    #[must_use]
    pub fn stdin(self) -> Vec<Vec<u8>> {
        let (mode, count) = self.parts();
        vec![[&[mode][..], &count.to_be_bytes()].concat()]
    }

    /// The count, big-endian.
    #[must_use]
    pub fn values(self) -> Vec<u8> {
        self.parts().1.to_be_bytes().to_vec()
    }
}

#[must_use]
pub fn probe(guests: &Guests, label: &str, probe: Probe) -> Execution {
    Execution::new(label, Arc::clone(&guests.probe), probe.stdin())
}

// Compose: `bincode(vks: Vec<[u32; 8]>)`, `bincode(public_values: Vec<Vec<u8>>)` ->
// `bincode(count: u32) || sha256(public values, concatenated)`, after `verify_sp1_proof` of each.

/// # Panics
/// Never: these encode.
#[must_use]
pub fn compose_stdin(children: &[([u32; 8], Vec<u8>)]) -> Vec<Vec<u8>> {
    let vks: Vec<[u32; 8]> = children.iter().map(|(vk, _)| *vk).collect();
    let values: Vec<Vec<u8>> = children.iter().map(|(_, values)| values.clone()).collect();
    vec![
        bincode::serialize(&vks).expect("encodes"),
        bincode::serialize(&values).expect("encodes"),
    ]
}

/// # Panics
/// With 2^32 children.
#[must_use]
pub fn compose_values(children: &[([u32; 8], Vec<u8>)]) -> Vec<u8> {
    let count = u32::try_from(children.len()).expect("fewer than 2^32 children");
    let all = children
        .iter()
        .fold(Sha256::new(), |hash, (_, values)| hash.chain_update(values));
    [&count.to_le_bytes()[..], &all.finalize()].concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inputs_and_values_follow_the_guests() {
        assert_eq!(leaf_values(b"").len(), 8);
        assert_eq!(leaf_values(b"a")[..1], *b"a");
        assert_eq!(bypass_stdin(Bypass::Recommit, b"m"), [vec![4, b'm']]);
        let children = [([1; 8], b"one".to_vec()), ([2; 8], b"two".to_vec())];
        let stdin = compose_stdin(&children);
        assert_eq!(stdin.len(), 2);
        assert_eq!(
            bincode::deserialize::<Vec<[u32; 8]>>(&stdin[0]).unwrap(),
            [[1; 8], [2; 8]]
        );
        let values = compose_values(&children);
        assert_eq!(values[..4], 2_u32.to_le_bytes());
        assert_eq!(values[4..], <[u8; 32]>::from(Sha256::digest(b"onetwo")));
    }
}
