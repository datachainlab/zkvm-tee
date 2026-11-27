//! zkvm-tee for SP1, outside the enclave: what a receipt claims, the protocol's SP1 messages, and
//! how a host builds them.
//!
//! - [`ProgramVKey`], [`public_values_digest`] and [`Statement`]: what an SP1 claim states, a
//!   program by its verifying key that exits with code 0 and commits public values of that
//!   digest. With the `claim` feature, `claim_digest` and `Statement::claim_digest`: the digest
//!   a receipt signs, `keccak256(keccak256("zkvm-tee.sp1.claim.v1") || programVKey ||
//!   sha256(publicValues))`.
//! - [`Sp1`]: the `zkvm_tee_protocol::Zkvm` whose `Attest` request is an [`AttestRequest`] and
//!   whose answer is an [`Attested`]; [`Request`] and [`Response`] are the protocol's messages
//!   for it.
//! - [`Execution`] and [`Tree`]: composition trees, flattened into requests.
//! - [`GROTH16_VERIFIER_HASH`] and [`GROTH16_VK_ROOT`]: what identifies the release's Groth16
//!   verifier.
//! - With the `attest` feature, `verify_receipt` and `verify_claim_document`, which recompute the
//!   claim from a verifying key and public values.
//!
//! Receipts, seals and claim documents are the ones every zkVM shares (`zkvm-tee-types`), with the
//! same domains as RISC Zero's; only the claim and its tag are SP1's.
mod claim;
mod groth16;
mod message;
mod request;
#[cfg(feature = "attest")]
mod verify;

#[cfg(feature = "claim")]
pub use claim::claim_digest;
pub use claim::{CLAIM_LABEL, KOALABEAR_PRIME, ProgramVKey, Statement, public_values_digest};
pub use groth16::{GROTH16_VERIFIER_HASH, GROTH16_VK_ROOT};
pub use message::{AttestRequest, Attested, Node, NodeReport, Request, Response, Sp1, caps};
pub use request::{Execution, Flattened, RequestBuilder, Tree};
#[cfg(feature = "attest")]
pub use verify::{verify_claim_document, verify_receipt};
