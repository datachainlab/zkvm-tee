//! The Rust model of the onchain registry, for tests and tools. It takes the same inputs as the
//! contracts would, so tests exercise the whole path without a chain. The models of each zkVM's
//! verifiers, which accept receipts from a registry's active signers, are in that zkVM's testkit
//! (for RISC Zero, `zkvm_tee_risc0_testkit::model`).
//!
//! [`Registry`]: evidence admission, registration, measurement policy, and key revocation. Each
//! key registers once, with a fixed expiry; peer evidence uses the current key lifetime. A key's
//! measurement must remain allowed. Revocation is permanent. Whether sealed keys register is
//! the policy's `sealed_keys`, which a registry fixes when it is deployed. Like
//! `ZkvmTeeNitroValidatorRegistry`, it can also require the certificates to be valid when the
//! key registers ([`Registry::checking_certificates_at_registration`]).
//!
//! Contract role authorization and pause state are outside this model.
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};
use zkvm_tee_attest::{AdmissionError, EvidenceError, EvidenceVerifier, Policy, Signer, Verifiers};
use zkvm_tee_types::{
    Address, Evidence, MeasurementDigest, PeerTimes, PlatformKind, VerifiedEvidence,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegisterError {
    Admission(AdmissionError),
    /// The key was revoked: it never registers again.
    Revoked(Address),
    /// A certificate of the evidence's chain ended before the registration
    /// ([`Registry::checking_certificates_at_registration`]).
    CertificateExpired {
        not_after_ms: u64,
        now_ms: u64,
    },
    /// The key registered already: a key registers once, with the document taken when it was
    /// generated.
    AlreadyRegistered(Address),
}

impl fmt::Display for RegisterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Admission(error) => write!(f, "{error}"),
            Self::Revoked(_) => f.write_str("the key was revoked"),
            Self::CertificateExpired {
                not_after_ms,
                now_ms,
            } => write!(
                f,
                "a certificate of the chain ended at {not_after_ms} (now {now_ms})"
            ),
            Self::AlreadyRegistered(_) => f.write_str("the key registered already"),
        }
    }
}

impl std::error::Error for RegisterError {}

impl From<AdmissionError> for RegisterError {
    fn from(error: AdmissionError) -> Self {
        Self::Admission(error)
    }
}

/// A key lifetime of zero, under which every key would expire as it registers
/// (`ZkvmTeeRegistry.InvalidMaxAge`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidMaxAge;

impl fmt::Display for InvalidMaxAge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the key lifetime is zero")
    }
}

impl std::error::Error for InvalidMaxAge {}

/// A document verified already, which [`Policy::admit`] takes as its verifier's result.
struct Verified(VerifiedEvidence);

impl EvidenceVerifier for Verified {
    fn kind(&self) -> PlatformKind {
        self.0.kind
    }

    fn verify(&self, _: &Evidence) -> Result<VerifiedEvidence, EvidenceError> {
        Ok(self.0.clone())
    }
}

pub struct Registry {
    policy: Policy,
    verifiers: Verifiers,
    signers: BTreeMap<Address, Signer>,
    revoked: BTreeSet<Address>,
    certificates_at_registration: bool,
}

impl Registry {
    /// # Errors
    /// The policy's key lifetime is zero.
    pub fn new(policy: Policy, verifiers: Verifiers) -> Result<Self, InvalidMaxAge> {
        if policy.max_age_ms == 0 {
            return Err(InvalidMaxAge);
        }
        Ok(Self {
            policy,
            verifiers,
            signers: BTreeMap::new(),
            revoked: BTreeSet::new(),
            certificates_at_registration: false,
        })
    }

    /// Match `ZkvmTeeNitroValidatorRegistry` by requiring unexpired certificates at registration,
    /// regardless of the key lifetime. Evidence verification also checks certificate validity
    /// at the document's issue time, which the contract does not: it would register a document
    /// dated before a certificate's `notBefore`, which the NSM does not issue.
    #[must_use]
    pub const fn checking_certificates_at_registration(mut self) -> Self {
        self.certificates_at_registration = true;
        self
    }

    /// Allow registrations and receipts from this measurement (`ZkvmTeeRegistry.allowMeasurement`).
    /// Previously registered keys become active again only if they are unrevoked and unexpired.
    pub fn allow_measurement(&mut self, measurement: MeasurementDigest) {
        self.policy.measurements.insert(measurement);
    }

    /// Refuse registrations and deactivate all registered keys of this measurement
    /// (`ZkvmTeeRegistry.disallowMeasurement`). Their registration and expiry are retained.
    pub fn disallow_measurement(&mut self, measurement: MeasurementDigest) {
        self.policy.measurements.remove(&measurement);
    }

    /// `ZkvmTeeRegistry.revoke`: deactivate these keys for good, registered or not; none of them
    /// ever registers again.
    pub fn revoke(&mut self, addresses: &[Address]) {
        self.revoked.extend(addresses.iter().copied());
    }

    /// The key lifetime for keys registered from now on, and at once for the peer evidence of
    /// every receipt (`ZkvmTeeRegistry.setMaxAge`). Keys already registered keep their expiry.
    /// # Errors
    /// The key lifetime is zero.
    pub const fn set_max_age(&mut self, max_age_ms: u64) -> Result<(), InvalidMaxAge> {
        if max_age_ms == 0 {
            return Err(InvalidMaxAge);
        }
        self.policy.max_age_ms = max_age_ms;
        Ok(())
    }

    /// Register the key `evidence` attests, with the current key lifetime. A key registers
    /// once.
    /// # Errors
    /// The policy does not admit the evidence, a certificate ended (when checked at registration),
    /// or the key was revoked or registered already.
    pub fn register(&mut self, evidence: &Evidence, now_ms: u64) -> Result<Address, RegisterError> {
        // The validator checks the chain before the registry reads the document.
        let verified = self
            .verifiers
            .verify(evidence)
            .map_err(AdmissionError::Evidence)?;
        if self.certificates_at_registration
            && let Some(not_after_ms) = verified.not_after_ms
            && now_ms > not_after_ms
        {
            return Err(RegisterError::CertificateExpired {
                not_after_ms,
                now_ms,
            });
        }
        // The policy admits what its verifiers return: given this result, it does not verify the
        // document again.
        let signer = self.policy.admit(
            &Verifiers::default().with(Verified(verified)),
            evidence,
            now_ms,
        )?;
        let address = signer.address;
        if self.revoked.contains(&address) {
            return Err(RegisterError::Revoked(address));
        }
        if self.signers.contains_key(&address) {
            return Err(RegisterError::AlreadyRegistered(address));
        }
        self.signers.insert(address, signer);
        Ok(address)
    }

    #[must_use]
    pub fn signer(&self, address: &Address) -> Option<&Signer> {
        self.signers.get(address)
    }

    /// Whether `address` may sign a receipt that relies on peer evidence at `peers`: the signer
    /// is registered, its measurement is allowed, it is not revoked or expired, and the peer
    /// evidence still counts under the current key lifetime.
    #[must_use]
    pub fn is_active(&self, address: &Address, peers: PeerTimes, now_ms: u64) -> bool {
        // The key's own document was issued not after the time it registered.
        !self.revoked.contains(address)
            && self.signers.get(address).is_some_and(|known| {
                now_ms < known.expires_at_ms
                    && self.policy.measurements.contains(&known.measurement)
                    && self.policy.peers_are_fresh(peers, now_ms)
            })
    }
}
