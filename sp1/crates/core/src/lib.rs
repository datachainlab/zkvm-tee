//! SP1's engine without SP1's crates. Always: what an executor reports about an execution and
//! what bounds it, and the program that the coordinator executes. With the `engine` feature:
//! the structural checks of an attest request, the resolution of its DAG with its peers' claims
//! and its budget, and the checks that decide which claims may be signed. That engine is the
//! enclave runtime's `zkvm_tee_protocol::Engine` for SP1, whose messages are `zkvm-tee-sp1`'s.
//! An `Adapter` of the pinned release derives the digest of each program's verifying key,
//! executes programs, and computes the step of the deferred-proofs digest.
//!
//! Each node passes `check` before its claim may back a parent's `verify_sp1_proof`.
#[cfg(feature = "engine")]
mod adapter;
#[cfg(feature = "engine")]
mod check;
#[cfg(feature = "engine")]
mod engine;
mod limits;
mod observation;
mod program;
#[cfg(all(test, feature = "engine"))]
mod testing;
#[cfg(feature = "engine")]
mod validate;

#[cfg(feature = "engine")]
pub use adapter::Adapter;
#[cfg(feature = "engine")]
pub use check::{CheckError, Checked, ChildClaim, DigestKind, check, deferred_chain};
#[cfg(feature = "engine")]
pub use engine::{Engine, ExecError, NodeOutcome, Resolved};
pub use limits::Limits;
pub use observation::{
    BackendError, Bounds, Commitments, DigestWords, NodeInput, Observation, Stats, Word,
};
pub use program::{Program, ProgramError};
#[cfg(feature = "engine")]
pub use validate::{RequestError, Validated, validate};
