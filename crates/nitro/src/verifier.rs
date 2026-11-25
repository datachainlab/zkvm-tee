use crate::document::{DocumentError, Root};
use alloc::string::ToString;
use zkvm_tee_attest::{EvidenceError, EvidenceVerifier};
use zkvm_tee_types::{Evidence, PlatformKind, VerifiedEvidence};

/// Nitro evidence against the AWS Nitro root ([`crate::evidence`]). Measurement, debug and
/// freshness are the policy's.
#[derive(Clone, Copy, Debug, Default)]
pub struct NitroVerifier;

impl EvidenceVerifier for NitroVerifier {
    fn kind(&self) -> PlatformKind {
        PlatformKind::Nitro
    }

    fn verify(&self, evidence: &Evidence) -> Result<VerifiedEvidence, EvidenceError> {
        verify(evidence, Root::Aws)
    }
}

/// Nitro evidence of simulated enclaves, against the simulation root ([`crate::sim`]), whose key
/// is public: for development only. A set of verifiers holds one verifier per platform, so it
/// trusts either the AWS Nitro root or this one.
#[cfg(feature = "sim")]
#[derive(Clone, Copy, Debug, Default)]
pub struct SimulatedNitroVerifier;

#[cfg(feature = "sim")]
impl EvidenceVerifier for SimulatedNitroVerifier {
    fn kind(&self) -> PlatformKind {
        PlatformKind::Nitro
    }

    fn verify(&self, evidence: &Evidence) -> Result<VerifiedEvidence, EvidenceError> {
        verify(evidence, Root::Simulation)
    }
}

fn verify(evidence: &Evidence, root: Root) -> Result<VerifiedEvidence, EvidenceError> {
    if evidence.kind != PlatformKind::Nitro {
        return Err(EvidenceError::UnknownKind(evidence.kind));
    }
    crate::evidence_under(&evidence.document, root).map_err(|error| match error {
        DocumentError::Format(error) => EvidenceError::Format(error),
        DocumentError::Signature => EvidenceError::Signature,
        error @ (DocumentError::Root(_) | DocumentError::Certificate(_)) => {
            EvidenceError::Certificate(error.to_string())
        }
    })
}
