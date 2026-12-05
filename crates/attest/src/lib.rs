//! What zkvm-tee needs from a TEE, and how evidence and receipts are verified.
//!
//! - [`Platform`]: enclave measurements, attestation over report data and a key field, trusted
//!   time, and entropy checks.
//! - [`EvidenceVerifier`]: one per platform; checks a document's signature, certificates and
//!   format. Shared by enclaves (peers' claim documents), hosts, clients and registries.
//! - [`Policy`]: which verified evidence admits a signing key ([`Policy::admit`], a key document
//!   or a sealed key's, which [`key_document`] reads) or a peer's claim ([`Policy::admit_claim`],
//!   a claim document): a measurement allowlist (empty means none; a debug enclave only by its
//!   own measurement), acceptance of KMS-sealed keys, freshness.
//! - [`KeyProvider`]: where the signing key comes from ([`Ephemeral`]: generated per boot; a
//!   sealing provider also seals a new key, and restores one with its generation document).
//! - [`verify_receipt`] and [`verify_claim_document`]: offchain checks of a receipt and of a
//!   claim document, for a claim the caller recomputed.
//!
//! Nothing here depends on a zkVM: claims are 32-byte digests, which each zkVM's crate computes.
mod keys;
mod platform;
mod policy;
mod verifier;

pub use keys::{Ephemeral, KeyError, KeyProvider, ProvidedKey};
pub use platform::{Platform, PlatformError};
pub use policy::{
    AdmissionError, AdmittedClaim, ClaimCheckError, KeyDocument, NO_EXPIRY, Policy,
    ReceiptCheckError, Signer, expiry, key_document, verify_claim_document, verify_receipt,
};
pub use verifier::{EvidenceError, EvidenceVerifier, Verifiers};
