//! Host side of zkvm-tee, for any zkVM. The host is not trusted: it chooses programs, inputs and
//! peers' claims, and the enclave derives every program identity and claim itself. A wrong
//! choice only fails.
//!
//! - [`client`]: framed requests to an enclave over TCP or vsock.
//! - [`kms`]: the host's signature of an enclave's KMS requests.
//! - [`relay`]: the enclave's connections to KMS, through a port of its parent.
//!
//! Each zkVM's crate builds its requests (for RISC Zero, `zkvm_tee_risc0::Execution`).
pub mod client;
pub mod kms;
pub mod relay;

pub use client::{Client, ClientError, Connection, Stream, Transport};
