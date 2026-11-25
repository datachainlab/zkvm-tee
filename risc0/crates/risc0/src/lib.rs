//! zkvm-tee for RISC Zero, outside the enclave: what a receipt claims, the protocol's RISC Zero
//! messages, and how a host builds them.
//!
//! - [`ok_claim_digest`] and [`journal_digest`]: the claim a receipt signs,
//!   `ReceiptClaim::ok(image_id, sha256(journal)).digest()`, as a RISC Zero proof of the same
//!   execution authenticates it, computed without RISC Zero's crates.
//! - [`Risc0`]: the `zkvm_tee_protocol::Zkvm` whose `Attest` request is an [`AttestRequest`] and
//!   whose answer is an [`Attested`]; [`Request`] and [`Response`] are the protocol's messages
//!   for it.
//! - [`Execution`] and [`Tree`]: composition trees, flattened into requests.
//! - With the `attest` feature, `verify_receipt` and `verify_claim_document`, which recompute
//!   the claim from an image ID and a journal, and `onchain`, the models of `Risc0TeeVerifier`
//!   and `Risc0ZkvmTeeVerifier`.
//!
//! The enclave's RISC Zero engine is in `zkvm-tee-risc0-core`, and the release's executor in
//! `zkvm-tee-risc0-exec`.
mod claim;
mod message;
#[cfg(feature = "attest")]
pub mod onchain;
mod request;
#[cfg(feature = "attest")]
mod verify;

pub use claim::{journal_digest, ok_claim_digest};
pub use message::{AttestRequest, Attested, Node, NodeReport, Request, Response, Risc0, caps};
pub use request::{Execution, Flattened, RequestBuilder, Tree};
#[cfg(feature = "attest")]
pub use verify::{verify_claim_document, verify_receipt};
