//! What zkvm-tee needs from a TEE, and how evidence and receipts are judged.
//!
//! - [`Platform`]: enclave measurements, attestation over report data and a key field, trusted
//!   time, and entropy checks.
//! - [`EvidenceVerifier`]: one per platform; checks a document's signature, certificates and
//!   format. Shared by enclaves (peers' claim documents), hosts, clients and registries.
//! - [`Policy`]: which verified evidence admits a signing key ([`Policy::admit`], a key document,
//!   whose signer [`key_document_signer`] reads) or a peer's claim ([`Policy::admit_claim`], a
//!   claim document): a measurement allow-list (empty means none; a debug enclave only by its own
//!   measurement), freshness.
//! - [`KeyProvider`]: where the signing key comes from ([`Ephemeral`]: generated per boot; a
//!   sealing provider restores a key with its generation document).
//! - [`verify_receipt`] and [`verify_claim_document`]: offchain checks of a receipt and of a
//!   claim document, for a claim the caller recomputed.
//! - [`onchain`]: the Rust model of the registry a chain would run.
//!
//! Nothing here depends on a zkVM: claims are 32-byte digests. Each zkVM's crate computes them,
//! and holds the models of its verifier contracts (for RISC Zero, `zkvm-tee-risc0`).
mod keys;
pub mod onchain;
mod platform;
mod policy;
mod verifier;

pub use keys::{Ephemeral, KeyError, KeyProvider, ProvidedKey};
pub use platform::{Platform, PlatformError};
pub use policy::{
    AdmissionError, AdmittedClaim, ClaimCheckError, NO_EXPIRY, Policy, ReceiptCheckError, Signer,
    expiry, key_document_signer, verify_claim_document, verify_receipt,
};
pub use verifier::{EvidenceError, EvidenceVerifier, Verifiers};
