//! RISC Zero's engine without RISC Zero's crates: the structural checks of an attest request, the
//! resolution of its DAG with its peers' claims and its budgets, and the checks that decide which
//! claims may be signed. It is the enclave runtime's `zkvm_tee_protocol::Engine` for RISC Zero,
//! whose messages are `zkvm-tee-risc0`'s. An [`Adapter`] of the pinned release loads programs,
//! derives their image IDs and executes them; for each execution it reports what [`check`]
//! compares, with the digests that only the release's code computes.
//!
//! Each node passes [`check`] before its claim may close a parent's assumption:
//! 1. exit code `Halted(0)` and zero input (`ok` claims only);
//! 2. the executor's pre-state is the image ID computed from the program;
//! 3. the output digest the Guest committed at halt (the value the circuit proves)
//!    equals the executor's record of journal writes and assumptions;
//! 4. every declared assumption was matched by itself, and every assumption left in the session
//!    claim has control root 0 and is the claim of one of the node's children (the executor
//!    closes the keccak root it recomputed);
//! 5. without those assumptions, the session claim is `ReceiptClaim::ok(image_id, journal)`.
mod adapter;
mod check;
mod engine;
mod limits;
mod validate;

pub use adapter::{
    Adapter, Assumption, BackendError, Bounds, ExitCode, NodeInput, Observed, Program,
    ProgramError, Recorded, RecordedOutput, SessionClaim, Stats,
};
pub use check::{CheckError, Checked, check};
pub use engine::{Engine, ExecError, NodeOutcome, Resolved};
pub use limits::Limits;
pub use validate::{RequestError, Validated, validate};
