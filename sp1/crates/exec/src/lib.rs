//! SP1's adapter for `zkvm-tee-sp1-core`, on the pinned release's crates: parsing programs and,
//! with the `engine` feature, deriving their verifying keys with SP1's core setup, the step of
//! the deferred-proofs digest, and `ReleaseAdapter`, which executes with a [`Backend`]. The
//! `execute` feature provides `InProcess`, which runs the executor in the calling process; a
//! `zkvm_tee_worker::Worker` runs each execution in a confined process of the worker binary,
//! whose entry point is `worker::run` (feature `worker`).
#[cfg(feature = "engine")]
mod adapter;
mod backend;
#[cfg(feature = "execute")]
mod execute;
mod program;
pub mod worker;

#[cfg(feature = "engine")]
pub use adapter::ReleaseAdapter;
pub use backend::Backend;
#[cfg(feature = "execute")]
pub use execute::InProcess;
pub use program::parse;
#[cfg(feature = "engine")]
pub use program::{CoreSetup, load_program};
