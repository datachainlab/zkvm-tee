//! End to end: the `zkvm-tee` binary against enclaves of both zkVMs, each running its executions in
//! confined workers, with `nitro serve` in front of them and their verifiers on Anvil.
//!
//! - [`qemu`]: enclaves of each zkVM's EIF in QEMU on any Linux machine, `make e2e` (CI runs
//!   it). Their NSM is simulated. It needs the EIFs, the image of `tools/qemu` (or its tools and
//!   QEMU), the test Guests of `make test-guests`, and Foundry's `anvil`. There, an enclave also
//!   meets failures around it: an NSM that fails, and a hardware RNG that is not its NSM's.
//! - [`nitro`]: Nitro enclaves of the same EIFs on a Nitro instance, `make nitro-e2e`, which
//!   also checks what QEMU cannot show: the AWS Nitro root, the only root under which an enclave
//!   there takes a peer, KMS sealing through the command line's own relay, and the host's vsock. It
//!   needs the EIFs, the test Guests and `anvil`.
//!
//! Both are ignored by a plain `cargo test`.
#![cfg(all(feature = "ethereum", feature = "serve"))]

mod nitro;
mod qemu;
mod support;
