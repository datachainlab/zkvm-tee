use std::{fmt, sync::Arc};
use zkvm_tee_types::{Evidence, PlatformKind, VerifiedEvidence};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvidenceError {
    /// No verifier for this platform is configured.
    UnknownKind(PlatformKind),
    /// The document does not parse, or a field has the wrong type or length.
    Format(String),
    /// The document's signature does not verify under its trust anchor.
    Signature,
    /// A certificate is invalid, untrusted or outside its validity period.
    Certificate(String),
}

impl fmt::Display for EvidenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownKind(kind) => write!(f, "no verifier for {kind:?} evidence"),
            Self::Format(error) => write!(f, "malformed evidence: {error}"),
            Self::Signature => f.write_str("evidence signature does not verify"),
            Self::Certificate(error) => write!(f, "evidence certificate: {error}"),
        }
    }
}

impl std::error::Error for EvidenceError {}

/// Checks one platform's documents: signature, certificate chain to a pinned root, format.
/// Certificates are verified at the document's issue time; whether it is too new or too old is
/// the policy's ([`crate::Policy`]).
pub trait EvidenceVerifier: Send + Sync {
    fn kind(&self) -> PlatformKind;

    /// # Errors
    /// See [`EvidenceError`].
    fn verify(&self, evidence: &Evidence) -> Result<VerifiedEvidence, EvidenceError>;
}

/// The verifiers a party accepts evidence from, one per platform.
#[derive(Clone, Default)]
pub struct Verifiers(Vec<Arc<dyn EvidenceVerifier>>);

impl Verifiers {
    /// Add the verifier of its platform.
    /// # Panics
    /// If there is one already: a party trusts one root of trust per platform, so a second
    /// verifier, such as one of simulated enclaves, would be silently ignored.
    #[must_use]
    pub fn with(mut self, verifier: impl EvidenceVerifier + 'static) -> Self {
        assert!(
            self.0.iter().all(|known| known.kind() != verifier.kind()),
            "a verifier of {:?} evidence is set already",
            verifier.kind()
        );
        self.0.push(Arc::new(verifier));
        self
    }

    /// # Errors
    /// No verifier for the evidence's platform, or the verifier rejects it.
    pub fn verify(&self, evidence: &Evidence) -> Result<VerifiedEvidence, EvidenceError> {
        let verifier = self
            .0
            .iter()
            .find(|verifier| verifier.kind() == evidence.kind)
            .ok_or(EvidenceError::UnknownKind(evidence.kind))?;
        let checked = verifier.verify(evidence)?;
        if checked.kind != evidence.kind || checked.measurement.kind() != evidence.kind {
            return Err(EvidenceError::Format(
                "verifier returned another platform's evidence".into(),
            ));
        }
        Ok(checked)
    }
}

impl fmt::Debug for Verifiers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries(self.0.iter().map(|verifier| verifier.kind()))
            .finish()
    }
}
