//! The executor's report of one execution, as a worker sends it to its coordinator, and what
//! produces it. These types do not require the in-process executor or the `execute` feature.
use risc0_zkvm::{Assumption, ExitCode, ReceiptClaim, sha::Digest};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use zkvm_tee_risc0_core::{BackendError, Bounds, NodeInput, Program, Stats};

/// Everything the executor reports about one execution. The adapter derives what the core's
/// checks compare from it; nothing here is trusted until they accept it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Observation {
    pub exit_code: ExitCode,
    /// Digest of the initial system state: the image ID of the executed memory image.
    pub pre_state: Digest,
    pub input: Digest,
    /// Journal writes, if the Guest halted with a non-zero output.
    #[serde(with = "serde_bytes")]
    pub journal: Option<Vec<u8>>,
    /// Every assumption the executor recorded, in order, including the keccak root.
    pub recorded: Vec<Recorded>,
    /// The executor's session claim. Its assumptions are the matched entries of `recorded`,
    /// less the keccak root, which the executor recomputed from the keccak requests it served.
    /// It names the journal by its digest; `journal` carries the bytes.
    pub claim: ReceiptClaim,
    /// The output digest the Guest wrote when it halted: the value the circuit proves.
    pub committed_output: Option<Digest>,
    pub stats: Stats,
    #[serde(with = "serde_bytes")]
    pub stdout: Vec<u8>,
    #[serde(with = "serde_bytes")]
    pub stderr: Vec<u8>,
}

/// One assumption syscall as the executor recorded it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recorded {
    /// The assumption the Guest declared, as it appears in the Guest's committed output.
    pub declared: Assumption,
    /// The entry the executor matched it with, which its session claim lists instead. `None`
    /// for a proven receipt, which this crate never supplies. For a declared control root 0,
    /// the executor matches an entry with the same claim and any control root.
    pub matched: Option<Assumption>,
}

/// Executes programs for the adapter: in the calling process or in a worker.
pub trait Backend: Send + Sync {
    /// Execute `program` once. Each claim in `resolved` is available to the Guest as
    /// `Assumption { claim, control_root: 0 }`, without a receipt.
    /// # Errors
    /// See [`BackendError`].
    fn execute(
        &self,
        program: &Program,
        input: &NodeInput<'_>,
        resolved: &BTreeSet<zkvm_tee_types::Digest>,
        bounds: &Bounds,
    ) -> Result<Observation, BackendError>;
}
