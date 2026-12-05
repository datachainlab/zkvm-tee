//! What the engine asks of the pinned release's adapter, and what the adapter reports of each
//! execution for [`check`](crate::check) to compare.
//!
//! An adapter is the release's code in the coordinator. The core relies on it for what only
//! that code defines: a program's image ID ([`Adapter::load`]), and the two digests that it
//! derives from an execution with the release's types ([`RecordedOutput::digest`],
//! [`SessionClaim::unconditional`]). The checks do not derive them again: they compare what
//! the adapter reports with each other, with the children's claims and with the `ok` claim,
//! whose journal digest the core computes itself. No signed claim holds an execution's
//! statistics or its captured output.
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fmt, time::Duration};
use zkvm_tee_risc0::journal_digest;
use zkvm_tee_types::Digest;

/// What the engine needs of a release: its programs, and executions of them.
pub trait Adapter: Send + Sync {
    /// Decode `blob`, a `ProgramBinary` or a user ELF that the release's kernel wraps, and compute
    /// its image ID. The loadable size must be checked against `max_image_bytes` before the
    /// memory image is built.
    /// # Errors
    /// See [`ProgramError`].
    fn load(&self, blob: &[u8], max_image_bytes: u64) -> Result<Program, ProgramError>;

    /// Execute `program` once within `bounds`, and report it. Each claim in `resolved` is
    /// available to the Guest as `Assumption { claim, control_root: 0 }`, without a receipt.
    /// # Errors
    /// See [`BackendError`].
    fn execute(
        &self,
        program: &Program,
        input: &NodeInput<'_>,
        resolved: &BTreeSet<Digest>,
        bounds: &Bounds,
    ) -> Result<Observed, BackendError>;
}

/// A loadable program and its image ID.
#[derive(Clone)]
pub struct Program {
    /// The `ProgramBinary` that is executed: the blob, or a user ELF wrapped in the release's
    /// v1compat kernel.
    pub binary: Vec<u8>,
    pub image_id: Digest,
}

impl fmt::Debug for Program {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Program")
            .field("image_id", &self.image_id)
            .field("binary_len", &self.binary.len())
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProgramError {
    /// Neither a `ProgramBinary` nor an ELF this executor accepts.
    Binary(String),
    /// A `ProgramBinary` with a kernel other than this build's v1compat kernel.
    Kernel,
    /// The ELF program headers ask for more memory than the limit.
    ImageSize { bytes: u64, max: u64 },
}

impl fmt::Display for ProgramError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Binary(error) => write!(f, "invalid program: {error}"),
            Self::Kernel => f.write_str("the program's kernel is not this build's v1compat kernel"),
            Self::ImageSize { bytes, max } => {
                write!(f, "program loads {bytes} bytes, more than {max}")
            }
        }
    }
}

impl std::error::Error for ProgramError {}

/// One execution as the adapter reports it.
#[derive(Clone, Debug)]
pub struct Observed {
    pub exit_code: ExitCode,
    /// Digest of the initial system state: the image ID of the executed memory image.
    pub pre_state: Digest,
    pub input: Digest,
    /// The output the executor recorded, if the Guest halted with a non-zero output.
    pub output: Option<RecordedOutput>,
    /// Every assumption the executor recorded, in order, including the keccak root.
    pub recorded: Vec<Recorded>,
    /// The executor's session claim, or the name of its pruned field: `output` (also when the
    /// claim has no output) or `assumptions`.
    pub session: Result<SessionClaim, &'static str>,
    /// The output digest the Guest wrote when it halted: the value the circuit proves.
    pub committed_output: Option<Digest>,
    pub stats: Stats,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// How an execution ended, as the release names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExitCode {
    Halted(u32),
    Paused(u32),
    SystemSplit,
    SessionLimit,
    /// Another exit code of the release, by its system and user parts.
    Other {
        system: u32,
        user: u32,
    },
}

/// A claim that an execution assumes, and the control root of the receipt that must resolve it:
/// 0 for a claim that the enclave closes with a child's claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Assumption {
    pub claim: Digest,
    pub control_root: Digest,
}

/// One assumption syscall as the executor recorded it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recorded {
    /// The assumption the Guest declared, as it appears in the Guest's committed output.
    pub declared: Assumption,
    /// The entry the executor matched it with, which its session claim lists instead. `None`
    /// for a proven receipt, which no adapter supplies. For a declared control root 0, the
    /// executor matches an entry with the same claim and any control root.
    pub matched: Option<Assumption>,
}

/// The journal of an execution, and the digest of the output that the executor's record makes
/// of it: `Output { journal, assumptions }` with the journal's digest and the declared
/// assumptions, in order. The journal's digest is computed here, once, for that output and for
/// the `ok` claim, so both are of the journal that the enclave returns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedOutput {
    journal: Vec<u8>,
    journal_digest: Digest,
    digest: Digest,
}

impl RecordedOutput {
    /// `journal`, and the digest that `output` derives from the journal's digest with the
    /// release's types.
    #[must_use]
    pub fn new(journal: Vec<u8>, output: impl FnOnce(Digest) -> Digest) -> Self {
        let journal_digest = journal_digest(&journal);
        Self {
            journal,
            journal_digest,
            digest: output(journal_digest),
        }
    }

    #[must_use]
    pub fn into_journal(self) -> Vec<u8> {
        self.journal
    }

    /// SHA-256 of the journal.
    #[must_use]
    pub const fn journal_digest(&self) -> Digest {
        self.journal_digest
    }

    /// The digest of the recorded output.
    #[must_use]
    pub const fn digest(&self) -> Digest {
        self.digest
    }
}

/// The executor's session claim. Its assumptions are the matched entries of the record, less
/// the keccak root, which the executor recomputed from the keccak requests it served.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionClaim {
    /// The assumptions left in its output, in order. `None` for a pruned one.
    pub assumptions: Vec<Option<Assumption>>,
    /// Its digest once its output lists no assumption, its other fields unchanged.
    pub unconditional: Digest,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    pub user_cycles: u64,
    pub paging_cycles: u64,
    pub total_cycles: u64,
    pub segments: u64,
    pub elapsed: Duration,
}

/// Host inputs of one execution.
#[derive(Clone, Copy, Debug)]
pub struct NodeInput<'a> {
    pub stdin: &'a [u8],
    pub args: &'a [String],
    pub env: &'a [(String, String)],
}

/// Per-execution limits an adapter enforces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bounds {
    pub user_cycles: u64,
    pub segments: u64,
    pub segment_po2: u32,
    pub capture_bytes: usize,
    /// The worker process's data limit, which it sets before it reads its job, so the job does
    /// not carry it. An executor in the calling process cannot set it.
    #[serde(skip)]
    pub data_bytes: Option<u64>,
}

/// The executor failed: an invalid program, a syscall error (including an assumption no
/// child resolves), a Guest panic or an exhausted bound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackendError(pub String);

impl fmt::Display for BackendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for BackendError {}
