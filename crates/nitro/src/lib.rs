//! zkvm-tee on AWS Nitro Enclaves.
//!
//! - [`document`]: NSM attestation documents, verified against the AWS Nitro root (or, with
//!   `sim`, the simulation root). `no_std` + `alloc`, so enclaves, hosts, offchain verifiers and
//!   zkVM Guests share it.
//! - [`evidence`]: zkvm-tee's reading of a verified document.
//! - `std`: [`NitroVerifier`], the `EvidenceVerifier` of `zkvm-tee-attest`.
//! - `nsm`: [`NsmPlatform`], the `Platform` inside an enclave.
//! - `sim`: simulated enclaves for development (module `sim`): documents under a simulation root,
//!   whose key is public, and `SimulatedNitroVerifier`, the only verifier that trusts it.
#![no_std]
extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

pub mod document;
#[cfg(feature = "nsm")]
mod nsm;
#[cfg(feature = "sim")]
pub mod sim;
#[cfg(feature = "std")]
mod verifier;

#[cfg(feature = "nsm")]
pub use nsm::NsmPlatform;
#[cfg(feature = "std")]
pub use verifier::NitroVerifier;
#[cfg(feature = "sim")]
pub use verifier::SimulatedNitroVerifier;

use document::{DocumentError, Root};
use zkvm_tee_types::{Measurement, PlatformKind, ReportData, VerifiedEvidence};

/// zkvm-tee's reading of a verified document ([`document::verify`]):
/// - `user_data` is the 32-byte report data: the mark of a key document or a claim binding;
/// - PCR0, PCR1 and PCR2 are the measurement; a debug enclave's are zeros, whatever its image;
/// - `public_key` is the signer's address in a key document (checked by policy).
///
/// `nonce` is not read: zkvm-tee enclaves set none.
/// # Errors
/// The document does not verify, or does not follow these rules.
pub fn evidence(document: &[u8]) -> Result<VerifiedEvidence, DocumentError> {
    evidence_under(document, Root::Aws)
}

/// [`evidence`], with the chain starting at `root`.
/// # Errors
/// The document does not verify, or does not follow these rules.
pub fn evidence_under(document: &[u8], root: Root) -> Result<VerifiedEvidence, DocumentError> {
    let verified = document::verify_under(document, root)?;
    let document = verified.document;
    let report_data = document
        .user_data
        .as_deref()
        .and_then(|user_data| <[u8; 32]>::try_from(user_data).ok())
        .map(ReportData)
        .ok_or_else(|| DocumentError::Format("`user_data` is not 32 bytes".into()))?;
    let pcr = |index| {
        document
            .pcrs
            .get(&index)
            .copied()
            .ok_or_else(|| DocumentError::Format(alloc::format!("PCR{index} is missing")))
    };
    let (pcr0, pcr1, pcr2) = (pcr(0)?, pcr(1)?, pcr(2)?);
    Ok(VerifiedEvidence {
        kind: PlatformKind::Nitro,
        measurement: Measurement::Nitro { pcr0, pcr1, pcr2 },
        report_data,
        public_key: document.public_key,
        issued_at_ms: document.timestamp_ms,
        not_after_ms: Some(verified.not_after_ms),
    })
}
