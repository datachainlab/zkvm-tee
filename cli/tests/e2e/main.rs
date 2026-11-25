//! End to end: the `zkvm-tee` binary against enclaves of both zkVMs, each running its executions in
//! confined workers, with `nitro serve` in front of them and their verifiers on Anvil.
//!
//! - [`simulated`]: simulated enclaves on any Linux machine, `make e2e` (CI runs it). It needs the
//!   simulation enclaves and workers that `make test` builds, the test Guests of
//!   `make test-guests`, and Foundry's `anvil`.
//! - [`nitro`]: Nitro enclaves of each zkVM's EIF on a Nitro instance, `make nitro-e2e`, which
//!   also checks what the simulation cannot: the AWS Nitro root, KMS sealing through the
//!   command line's own relay, and vsock. It needs the EIFs, a KMS key bound to each, the test
//!   Guests and `anvil`.
//!
//! Both are ignored by a plain `cargo test`.
#![cfg(all(feature = "ethereum", feature = "serve"))]

mod nitro;
mod simulated;
mod support;
