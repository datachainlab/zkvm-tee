use crate::document::{DocumentError, Root};
use alloc::string::ToString;
use zkvm_tee_attest::{EvidenceError, EvidenceVerifier};
use zkvm_tee_types::{Evidence, PlatformKind, VerifiedEvidence};

/// Nitro evidence under one root ([`crate::evidence_under`]): by default the AWS Nitro root.
/// Measurement, debug and freshness are the policy's.
#[derive(Clone, Debug)]
pub struct NitroVerifier {
    root: Root,
}

impl NitroVerifier {
    /// The verifier of documents whose chain starts with `root`.
    #[must_use]
    pub const fn new(root: Root) -> Self {
        Self { root }
    }

    /// The verifier of simulated enclaves' documents, under the simulation root
    /// ([`crate::sim`]), whose key is public: for development only. A set of verifiers holds
    /// one verifier per platform, so it trusts either the AWS Nitro root or this one.
    #[cfg(feature = "sim")]
    #[must_use]
    pub const fn simulated() -> Self {
        Self::new(Root::SIMULATION)
    }
}

/// The verifier of real enclaves' documents, under the AWS Nitro root.
impl Default for NitroVerifier {
    fn default() -> Self {
        Self::new(Root::AWS)
    }
}

impl EvidenceVerifier for NitroVerifier {
    fn kind(&self) -> PlatformKind {
        PlatformKind::Nitro
    }

    fn verify(&self, evidence: &Evidence) -> Result<VerifiedEvidence, EvidenceError> {
        if evidence.kind != PlatformKind::Nitro {
            return Err(EvidenceError::UnknownKind(evidence.kind));
        }
        crate::evidence_under(&evidence.document, self.root.clone()).map_err(|error| match error {
            DocumentError::Format(error) => EvidenceError::Format(error),
            DocumentError::Signature => EvidenceError::Signature,
            error @ (DocumentError::Root(_) | DocumentError::Certificate(_)) => {
                EvidenceError::Certificate(error.to_string())
            }
        })
    }
}
