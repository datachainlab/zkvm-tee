//! RISC Zero's adapter for `zkvm-tee-risc0-core`, on the pinned release's crates: programs and
//! their image IDs, the executor, and the digests of what it observed that the core's checks
//! compare. [`ReleaseAdapter`] executes with a [`Backend`]. The optional `execute` feature
//! provides `InProcess`, which runs the executor in the calling process. A
//! `zkvm_tee_worker::Worker` runs each execution in a confined process of the worker binary,
//! whose entry point is `worker::run` (feature `worker`).
mod adapter;
mod backend;
mod digest;
#[cfg(feature = "execute")]
mod execute;
mod program;
pub mod worker;

pub use adapter::ReleaseAdapter;
pub use backend::{Backend, Observation, Recorded};
pub use digest::{from_risc0, to_risc0};
#[cfg(feature = "execute")]
pub use execute::InProcess;
pub use program::load_program;
