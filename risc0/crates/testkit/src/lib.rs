//! Inputs and expected journals of the zkvm-tee test Guests (`risc0/test-guests/`), and the models
//! of the RISC Zero verifier contracts ([`model`]), shared by tests and the differential tool. Not
//! part of the library.
//!
//! Build the Guests first:
//! `cargo run --manifest-path risc0/test-guests/builder/Cargo.toml --locked --release`.
//! `ZKVM_TEE_RISC0_TEST_GUESTS` overrides the default `target/risc0-test-guests`.
use std::path::PathBuf;
use zkvm_tee_risc0::{Execution, Tree, journal_digest};
use zkvm_tee_types::{Digest, keccak256};

mod artifact;
pub mod model;
pub use artifact::Artifact;

pub const LEAF: &str = "zkvm-tee-risc0-test-leaf";
pub const COMPOSE: &str = "zkvm-tee-risc0-test-compose";
pub const BYPASS: &str = "zkvm-tee-risc0-test-bypass";
pub const PROBE: &str = "zkvm-tee-risc0-test-probe";

#[must_use]
pub fn guest_dir() -> PathBuf {
    std::env::var_os("ZKVM_TEE_RISC0_TEST_GUESTS").map_or_else(
        || {
            PathBuf::from(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../../target/risc0-test-guests"
            ))
        },
        PathBuf::from,
    )
}

/// The four test Guests.
#[derive(Clone, Debug)]
pub struct Guests {
    pub leaf: Artifact,
    pub compose: Artifact,
    pub bypass: Artifact,
    pub probe: Artifact,
}

impl Guests {
    /// # Panics
    /// If a build record is missing or stale.
    #[must_use]
    pub fn load() -> Self {
        let directory = guest_dir();
        let named = |name| Artifact::load(&directory, name).expect("test Guest record");
        Self {
            leaf: named(LEAF),
            compose: named(COMPOSE),
            bypass: named(BYPASS),
            probe: named(PROBE),
        }
    }
}

fn len32(len: usize) -> [u8; 4] {
    u32::try_from(len).expect("length").to_be_bytes()
}

// Leaf: `secret32 || message` -> `keccak256(keccak256(secret) || message)`.

#[must_use]
pub fn leaf_stdin(secret: &[u8; 32], message: &[u8]) -> Vec<u8> {
    [&secret[..], message].concat()
}

#[must_use]
pub fn leaf_target(secret: &[u8; 32], message: &[u8]) -> Vec<u8> {
    keccak256(&[&keccak256(&[secret]), message]).to_vec()
}

#[must_use]
pub fn leaf(guests: &Guests, label: &str, secret: u8, message: &[u8]) -> Execution {
    Execution::new(
        label,
        guests.leaf.program.clone(),
        leaf_stdin(&[secret; 32], message),
    )
}

// Compose: `mode8 || count16 || count * (image32 || len32 || journal) || tail`.

/// Mode-specific tail of a compose input.
#[derive(Clone, Copy, Debug)]
pub enum Tail {
    None,
    /// Also call `verify_assumption2(claim, 0)`, which the executor never looks up.
    Unresolved(Digest),
    /// Halt with this user exit code after committing.
    Exit(u8),
}

/// # Panics
/// With more than `u16::MAX` requirements.
#[must_use]
pub fn compose_stdin(requirements: &[(Digest, Vec<u8>)], tail: Tail) -> Vec<u8> {
    let mode = match tail {
        Tail::None => 0,
        Tail::Unresolved(_) => 1,
        Tail::Exit(_) => 2,
    };
    let mut out = vec![mode];
    out.extend_from_slice(
        &u16::try_from(requirements.len())
            .expect("count")
            .to_be_bytes(),
    );
    for (image, journal) in requirements {
        out.extend_from_slice(image.as_bytes());
        out.extend_from_slice(&len32(journal.len()));
        out.extend_from_slice(journal);
    }
    match tail {
        Tail::None => {}
        Tail::Unresolved(claim) => out.extend_from_slice(claim.as_bytes()),
        Tail::Exit(code) => out.push(code),
    }
    out
}

/// `count16 || count * (image32 || sha256(journal)32)`.
/// # Panics
/// With more than `u16::MAX` requirements.
#[must_use]
pub fn compose_journal(requirements: &[(Digest, Vec<u8>)]) -> Vec<u8> {
    let mut out = u16::try_from(requirements.len())
        .expect("count")
        .to_be_bytes()
        .to_vec();
    for (image, journal) in requirements {
        out.extend_from_slice(image.as_bytes());
        out.extend_from_slice(journal_digest(journal).as_bytes());
    }
    out
}

#[must_use]
pub fn compose(
    guests: &Guests,
    label: &str,
    requirements: &[(Digest, Vec<u8>)],
    tail: Tail,
    children: Vec<Tree>,
) -> Execution {
    Execution::new(
        label,
        guests.compose.program.clone(),
        compose_stdin(requirements, tail),
    )
    .children(children)
}

/// `root ⊢ [leaf-a, mid ⊢ [leaf-b]]`, with the root's journal.
#[must_use]
pub fn nested(guests: &Guests) -> (Execution, Vec<u8>) {
    let image = guests.leaf.image_id;
    let mid = vec![(image, leaf_target(&[2; 32], b"pay:bob"))];
    let root = vec![
        (image, leaf_target(&[1; 32], b"pay:alice")),
        (guests.compose.image_id, compose_journal(&mid)),
    ];
    let request = compose(
        guests,
        "root",
        &root,
        Tail::None,
        vec![
            Tree::Execute(leaf(guests, "leaf-a", 1, b"pay:alice")),
            Tree::Execute(compose(
                guests,
                "mid",
                &mid,
                Tail::None,
                vec![Tree::Execute(leaf(guests, "leaf-b", 2, b"pay:bob"))],
            )),
        ],
    );
    (request, compose_journal(&root))
}

/// Independent items `item-i ⊢ [leaf]` for an aggregation.
#[must_use]
pub fn items(guests: &Guests) -> Vec<Execution> {
    [3_u8, 4]
        .into_iter()
        .enumerate()
        .map(|(i, secret)| {
            compose(
                guests,
                &format!("item-{i}"),
                &[(
                    guests.leaf.image_id,
                    leaf_target(&[secret; 32], b"pay:item"),
                )],
                Tail::None,
                vec![Tree::Execute(leaf(guests, "leaf", secret, b"pay:item"))],
            )
        })
        .collect()
}

// Bypass: `mode8 || tail`.

/// How `guests/bypass` produces its output.
#[derive(Clone, Debug)]
pub enum Bypass {
    /// `env::commit_slice(journal)`: the honest control.
    Commit(Vec<u8>),
    /// Raw `sys_write(JOURNAL, journal)`: the executor records `journal`, the Guest commits an
    /// empty one.
    UnhashedJournal(Vec<u8>),
    /// Commits `journal`, then halts with an output that also lists `Assumption { claim, 0 }`,
    /// without the assumption syscall.
    UnlistedAssumption(Digest, Vec<u8>),
}

#[must_use]
pub fn bypass_stdin(bypass: &Bypass) -> Vec<u8> {
    match bypass {
        Bypass::Commit(journal) => [&[0][..], journal].concat(),
        Bypass::UnhashedJournal(journal) => [&[1][..], journal].concat(),
        Bypass::UnlistedAssumption(claim, journal) => {
            [&[2][..], claim.as_bytes(), journal].concat()
        }
    }
}

#[must_use]
pub fn bypass(guests: &Guests, label: &str, mode: &Bypass) -> Execution {
    Execution::new(label, guests.bypass.program.clone(), bypass_stdin(mode))
}

// Probe: `mode8 || tail`.

/// One mode of `guests/probe`.
#[derive(Clone, Debug)]
pub enum Probe {
    /// Journal: the arguments and the value of this environment variable.
    Context(String),
    /// Writes the bytes to stdout and stderr.
    Output(Vec<u8>),
    /// Never halts.
    Spin,
    /// Touches this many fresh 4 KiB pages.
    Memory(u32),
    /// Commits a journal of this length.
    Journal(u32),
    /// `verify_integrity` of the claim that `image` halted with `exit` after committing
    /// `journal`.
    Integrity {
        exit: u8,
        image: Digest,
        journal: Vec<u8>,
    },
    /// `keccak256(data)` through the keccak accelerator: one keccak batch.
    Keccak(Vec<u8>),
    /// Like [`Probe::Keccak`], then declares `(claim, control_root)` and `(claim, 0)`.
    Alias {
        claim: Digest,
        control_root: Digest,
        data: Vec<u8>,
    },
}

#[must_use]
pub fn probe_stdin(probe: &Probe) -> Vec<u8> {
    match probe {
        Probe::Context(name) => [&[0][..], name.as_bytes()].concat(),
        Probe::Output(bytes) => [&[1][..], bytes].concat(),
        Probe::Spin => vec![2],
        Probe::Memory(pages) => [&[3][..], &pages.to_be_bytes()].concat(),
        Probe::Journal(len) => [&[4][..], &len.to_be_bytes()].concat(),
        Probe::Integrity {
            exit,
            image,
            journal,
        } => [&[5, *exit][..], image.as_bytes(), journal].concat(),
        Probe::Keccak(data) => [&[6][..], data].concat(),
        Probe::Alias {
            claim,
            control_root,
            data,
        } => [&[7][..], claim.as_bytes(), control_root.as_bytes(), data].concat(),
    }
}

#[must_use]
pub fn probe(guests: &Guests, label: &str, probe: &Probe) -> Execution {
    Execution::new(label, guests.probe.program.clone(), probe_stdin(probe))
}

/// Journal of [`Probe::Context`].
#[must_use]
pub fn context_journal(args: &[&str], value: Option<&str>) -> Vec<u8> {
    let mut out = len32(args.len()).to_vec();
    for arg in args {
        out.extend_from_slice(&len32(arg.len()));
        out.extend_from_slice(arg.as_bytes());
    }
    match value {
        Some(value) => {
            out.extend_from_slice(&len32(value.len()));
            out.extend_from_slice(value.as_bytes());
        }
        None => out.extend_from_slice(&u32::MAX.to_be_bytes()),
    }
    out
}

/// Journal of [`Probe::Journal`].
/// # Panics
/// Never: `i mod 251` fits a byte.
#[must_use]
pub fn journal_pattern(len: u32) -> Vec<u8> {
    (0..len)
        .map(|i| u8::try_from(i % 251).expect("byte"))
        .collect()
}
