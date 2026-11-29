//! Admission of signing keys and of peers' claims, and checks of what they attest.
use crate::verifier::{EvidenceError, Verifiers};
use std::{collections::BTreeSet, fmt};
use zkvm_tee_types::{
    Address, Digest, Evidence, MeasurementDigest, PeerTimes, PlatformKind, ReceiptError,
    ReportData, TeeReceipt, VerifiedEvidence,
};

/// The key lifetime of keys that never expire: [`expiry`] saturates at it. Such a key stops only by
/// revocation, by the withdrawal of its measurement, or by a pause.
pub const NO_EXPIRY: u64 = u64::MAX;

/// Measurement and freshness rules for key documents, claim documents, and receipts.
/// An empty measurement allow-list admits nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Policy {
    /// The enclave images admitted. An image fixes what its keys sign and how its claims are
    /// resolved, so its measurement names both. Debug enclaves have one measurement whatever
    /// their image, with PCR0 to PCR2 of zeros; their memory is open to the host, so allowing it
    /// admits any code: for development only. Which root the evidence chains to (the AWS Nitro
    /// root, or the public simulation root) is the verifier's, not the policy's.
    pub measurements: BTreeSet<MeasurementDigest>,
    /// The key lifetime `k`: a document admits its key, or its claim, until `issued + k`, or
    /// for good with [`NO_EXPIRY`]. The same rule applies to the peer evidence a receipt relies
    /// on ([`Policy::peers_are_fresh`]).
    pub max_age_ms: u64,
    /// Whether to admit signing keys sealed with AWS KMS. Protecting these keys relies on KMS
    /// enforcing the key policy set by their generating enclave.
    pub accept_kms_sealed_keys: bool,
}

/// A signing key admitted from its generation document.
/// Receipt verification also checks the measurement against the caller's current policy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signer {
    /// The enclave measurement authenticated by the generation document.
    pub measurement: MeasurementDigest,
    /// The secp256k1 address that the document's report data names.
    pub address: Address,
    /// Whether the generation document says the enclave sealed the signing key with a KMS data key.
    pub kms_sealed: bool,
    pub kind: PlatformKind,
    /// The document's trusted issue time, in Unix milliseconds.
    pub issued_at_ms: u64,
    /// Exclusive expiry, in Unix milliseconds, fixed by the policy at admission.
    pub expires_at_ms: u64,
}

impl Signer {
    /// Whether `now_ms` is within the original admission lifetime.
    /// This does not check current measurement policy or onchain revocation.
    #[must_use]
    pub const fn is_active(&self, now_ms: u64) -> bool {
        self.issued_at_ms <= now_ms && now_ms < self.expires_at_ms
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AdmissionError {
    Evidence(EvidenceError),
    Measurement(MeasurementDigest),
    /// The key document names no signer: not 20 bytes after its kind, or the zero address.
    NoSigner,
    /// The report data is not a key document's: it is empty, or its kind is another.
    Binding,
    /// The generation document names a KMS-sealed key and the policy refuses such keys.
    KmsSealedKey,
    /// The report data is not a claim document's for this claim and this peer time.
    ClaimBinding,
    Future {
        issued_at_ms: u64,
        now_ms: u64,
    },
    Expired {
        expires_at_ms: u64,
        now_ms: u64,
    },
}

impl fmt::Display for AdmissionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Evidence(error) => write!(f, "{error}"),
            Self::Measurement(digest) => write!(f, "measurement {digest} is not allowed"),
            Self::NoSigner => f.write_str("key document names no signer address"),
            Self::Binding => f.write_str("report data is not a key document's"),
            Self::KmsSealedKey => f.write_str("KMS-sealed keys are not admitted"),
            Self::ClaimBinding => {
                f.write_str("report data is not a claim document's for the claim and its peer time")
            }
            Self::Future {
                issued_at_ms,
                now_ms,
            } => write!(f, "evidence issued at {issued_at_ms}, after now ({now_ms})"),
            Self::Expired {
                expires_at_ms,
                now_ms,
            } => write!(f, "evidence expired at {expires_at_ms} (now {now_ms})"),
        }
    }
}

impl std::error::Error for AdmissionError {}

/// What a key document names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyDocument {
    /// The signer: the 20 bytes after the kind of the report data.
    pub signer: Address,
    /// Whether the document's kind says the enclave sealed the signing key with a KMS data key.
    pub kms_sealed: bool,
}

/// What the report data of a key document, including a KMS-sealed key's document, names. The zero
/// address names no signer: registries refuse it, as `ecrecover` returns it when recovery fails.
/// # Errors
/// [`AdmissionError::Binding`] if the report data is empty or of another kind,
/// [`AdmissionError::NoSigner`] if what follows the kind is not a 20-byte address other than zero.
pub fn key_document(report_data: &ReportData) -> Result<KeyDocument, AdmissionError> {
    let (kms_sealed, signer) = match report_data.0.as_slice() {
        [ReportData::KEY_DOCUMENT, signer @ ..] => (false, signer),
        [ReportData::KMS_SEALED_KEY_DOCUMENT, signer @ ..] => (true, signer),
        _ => return Err(AdmissionError::Binding),
    };
    let signer = Address::try_from(signer)
        .ok()
        .filter(|address| *address != [0; 20])
        .ok_or(AdmissionError::NoSigner)?;
    Ok(KeyDocument { signer, kms_sealed })
}

/// When evidence issued at `issued_at_ms` stops counting under the key lifetime `k`:
/// `issued_at_ms + k`, saturating. The lifetime may outlast the document's certificates, so that
/// a sealed key outlives its boot.
#[must_use]
pub const fn expiry(k: u64, issued_at_ms: u64) -> u64 {
    issued_at_ms.saturating_add(k)
}

impl Policy {
    /// Whether the peer evidence a receipt relies on still counts at `now_ms`, under the same
    /// rule as a signer's own evidence: not expired ([`expiry`]).
    #[must_use]
    pub const fn peers_are_fresh(&self, peers: PeerTimes, now_ms: u64) -> bool {
        now_ms < expiry(self.max_age_ms, peers.oldest_evidence_ms)
    }

    /// Admit the key that `evidence` attests, at `now_ms`.
    /// # Errors
    /// The first rule the evidence breaks.
    pub fn admit(
        &self,
        verifiers: &Verifiers,
        evidence: &Evidence,
        now_ms: u64,
    ) -> Result<Signer, AdmissionError> {
        let verified = verifiers
            .verify(evidence)
            .map_err(AdmissionError::Evidence)?;
        self.admit_verified(&verified, now_ms)
    }

    /// Apply admission policy after the caller verified the document's signature and chain.
    pub(crate) fn admit_verified(
        &self,
        verified: &VerifiedEvidence,
        now_ms: u64,
    ) -> Result<Signer, AdmissionError> {
        let measurement = self.check_measurement(verified)?;
        let key = key_document(&verified.report_data)?;
        if key.kms_sealed && !self.accept_kms_sealed_keys {
            return Err(AdmissionError::KmsSealedKey);
        }
        let expires_at_ms = self.expires_at(verified.issued_at_ms, now_ms)?;
        Ok(Signer {
            measurement,
            address: key.signer,
            kms_sealed: key.kms_sealed,
            kind: verified.kind,
            issued_at_ms: verified.issued_at_ms,
            expires_at_ms,
        })
    }

    /// Admit the claim that a claim document attests, at `now_ms`: `claim_digest`, relying on
    /// peer evidence at `peers`, both bound by the document. No key is involved.
    /// # Errors
    /// The first rule the document breaks.
    pub fn admit_claim(
        &self,
        verifiers: &Verifiers,
        document: &Evidence,
        claim_digest: Digest,
        peers: PeerTimes,
        now_ms: u64,
    ) -> Result<AdmittedClaim, AdmissionError> {
        let verified = verifiers
            .verify(document)
            .map_err(AdmissionError::Evidence)?;
        let measurement = self.check_measurement(&verified)?;
        if verified.report_data != ReportData::claim(&claim_digest, peers) {
            return Err(AdmissionError::ClaimBinding);
        }
        let expires_at_ms = self.expires_at(verified.issued_at_ms, now_ms)?;
        Ok(AdmittedClaim {
            claim_digest,
            kind: verified.kind,
            measurement,
            peers,
            issued_at_ms: verified.issued_at_ms,
            expires_at_ms,
        })
    }

    /// Check the measurement after the platform signature and certificates have been verified.
    fn check_measurement(
        &self,
        verified: &VerifiedEvidence,
    ) -> Result<MeasurementDigest, AdmissionError> {
        let measurement = verified.measurement.digest();
        if !self.measurements.contains(&measurement) {
            return Err(AdmissionError::Measurement(measurement));
        }
        Ok(measurement)
    }

    /// The end of admission of a document issued at `issued_at_ms`, which must be admitted at
    /// `now_ms`.
    fn expires_at(&self, issued_at_ms: u64, now_ms: u64) -> Result<u64, AdmissionError> {
        if issued_at_ms > now_ms {
            return Err(AdmissionError::Future {
                issued_at_ms,
                now_ms,
            });
        }
        let expires_at_ms = expiry(self.max_age_ms, issued_at_ms);
        if now_ms >= expires_at_ms {
            return Err(AdmissionError::Expired {
                expires_at_ms,
                now_ms,
            });
        }
        Ok(expires_at_ms)
    }
}

/// A claim that a peer's claim document attests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdmittedClaim {
    pub claim_digest: Digest,
    pub kind: PlatformKind,
    pub measurement: MeasurementDigest,
    /// The peer evidence the claim relies on, as the document binds it.
    pub peers: PeerTimes,
    /// The document's platform-signed issue time.
    pub issued_at_ms: u64,
    /// The document is admitted while `now < expires_at_ms`.
    pub expires_at_ms: u64,
}

impl AdmittedClaim {
    /// The peer evidence that a claim relying on this one relies on: this document, and what
    /// this claim relies on.
    #[must_use]
    pub fn times(&self) -> PeerTimes {
        self.peers.min(PeerTimes {
            oldest_evidence_ms: self.issued_at_ms,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReceiptCheckError {
    /// The receipt is over another claim than the expected one.
    Claim {
        expected: Digest,
        signed: Digest,
    },
    Signature(ReceiptError),
    /// Signed by another key than the admitted signer.
    Signer {
        expected: Address,
        actual: Address,
    },
    /// The signer is outside its lifetime, or its measurement is no longer allowed.
    Inactive,
    /// The peer evidence the claim relies on no longer counts.
    StalePeers {
        peers: PeerTimes,
        now_ms: u64,
    },
}

impl fmt::Display for ReceiptCheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Claim { expected, signed } => {
                write!(f, "receipt signs claim {signed}, expected {expected}")
            }
            Self::Signature(error) => write!(f, "{error}"),
            Self::Signer { .. } => f.write_str("signature is not from the attested key"),
            Self::Inactive => f.write_str("signer is not active"),
            Self::StalePeers { peers, now_ms } => stale(f, *peers, *now_ms),
        }
    }
}

impl std::error::Error for ReceiptCheckError {}

/// Check that `receipt` is `signer`'s signature over `expected`, that the signer is within its
/// lifetime at `now_ms`, and that the current `policy` still allows its measurement and finds the
/// peer evidence fresh. `expected` is the claim the caller recomputed from what it verifies, never
/// the receipt's: each zkVM's crate does so (for RISC Zero, `zkvm_tee_risc0::verify_receipt` from
/// the image ID and journal). A cached signer does not bypass a later change to the measurement
/// allow-list. Admit the key again if [`Policy::accept_kms_sealed_keys`] changes. An onchain
/// registry fixes this setting at deployment.
/// # Errors
/// See [`ReceiptCheckError`].
pub fn verify_receipt(
    receipt: &TeeReceipt,
    expected: Digest,
    signer: &Signer,
    policy: &Policy,
    now_ms: u64,
) -> Result<(), ReceiptCheckError> {
    if receipt.claim_digest != expected {
        return Err(ReceiptCheckError::Claim {
            expected,
            signed: receipt.claim_digest,
        });
    }
    let actual = receipt.signer().map_err(ReceiptCheckError::Signature)?;
    if actual != signer.address {
        return Err(ReceiptCheckError::Signer {
            expected: signer.address,
            actual,
        });
    }
    if !signer.is_active(now_ms) || !policy.measurements.contains(&signer.measurement) {
        return Err(ReceiptCheckError::Inactive);
    }
    if !policy.peers_are_fresh(receipt.peers, now_ms) {
        return Err(ReceiptCheckError::StalePeers {
            peers: receipt.peers,
            now_ms,
        });
    }
    Ok(())
}

fn stale(f: &mut fmt::Formatter<'_>, peers: PeerTimes, now_ms: u64) -> fmt::Result {
    write!(
        f,
        "peer evidence issued at {} no longer counts (now {now_ms})",
        peers.oldest_evidence_ms
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClaimCheckError {
    /// The document does not attest the claim under the policy.
    Admission(AdmissionError),
    /// The peer evidence the claim relies on no longer counts.
    StalePeers { peers: PeerTimes, now_ms: u64 },
}

impl fmt::Display for ClaimCheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Admission(error) => write!(f, "{error}"),
            Self::StalePeers { peers, now_ms } => stale(f, *peers, *now_ms),
        }
    }
}

impl std::error::Error for ClaimCheckError {}

/// Check a root's claim document offchain, without a chain or a key: it attests `claim_digest`
/// relying on peer evidence at `peers` (the response gives them), it is admitted under `policy`
/// at `now_ms`, and that peer evidence is fresh too. `claim_digest` is the claim the caller
/// recomputed, never the response's (for RISC Zero, `zkvm_tee_risc0::verify_claim_document` does so
/// from the image ID and journal).
/// # Errors
/// See [`ClaimCheckError`].
pub fn verify_claim_document(
    document: &Evidence,
    claim_digest: Digest,
    peers: PeerTimes,
    verifiers: &Verifiers,
    policy: &Policy,
    now_ms: u64,
) -> Result<AdmittedClaim, ClaimCheckError> {
    let admitted = policy
        .admit_claim(verifiers, document, claim_digest, peers, now_ms)
        .map_err(ClaimCheckError::Admission)?;
    if !policy.peers_are_fresh(peers, now_ms) {
        return Err(ClaimCheckError::StalePeers { peers, now_ms });
    }
    Ok(admitted)
}
