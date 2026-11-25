//! Rust models of the RISC Zero verifiers on a registry: they take the same inputs as the
//! contracts and recover signers with the same `ecrecover` rules, so tests exercise the whole path
//! without a chain. The registry's model is `zkvm_tee_attest::onchain::Registry`.
//!
//! - [`TeeVerifier`] (`Risc0TeeVerifier`): the TEE receipt alone. Placed next to a RISC Zero
//!   verifier in a router, it makes either factor sufficient.
//! - [`ZkvmTeeVerifier`] (`Risc0ZkvmTeeVerifier`): the TEE receipt AND a RISC Zero seal for the
//!   same claim through `verify(seal, imageId, journalDigest)`.
//!
//! Contract role authorization and pause state are outside this model.
use crate::ok_claim_digest;
use std::fmt;
use zkvm_tee_attest::onchain::Registry;
use zkvm_tee_types::{Address, Digest, ReceiptError, TeeReceipt};

/// The RISC Zero factor (`IRiscZeroVerifier.verifyIntegrity` of an `ok` claim).
pub trait InnerVerifier {
    /// # Errors
    /// The seal does not authenticate `claim_digest`.
    fn verify_integrity(&self, seal: &[u8], claim_digest: &Digest) -> Result<(), String>;
}

/// Model of `RiscZeroMockVerifier`: `seal = selector || claim_digest`. It checks that both
/// factors name the same claim; it is not a proof.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MockRisc0Verifier {
    pub selector: [u8; 4],
}

impl MockRisc0Verifier {
    #[must_use]
    pub fn seal(&self, claim_digest: &Digest) -> Vec<u8> {
        [&self.selector[..], claim_digest.as_bytes()].concat()
    }
}

impl InnerVerifier for MockRisc0Verifier {
    fn verify_integrity(&self, seal: &[u8], claim_digest: &Digest) -> Result<(), String> {
        if seal == self.seal(claim_digest) {
            Ok(())
        } else {
            Err("mock RISC Zero seal does not match the claim".into())
        }
    }
}

/// The `SELECTOR` of RISC Zero's `RiscZeroGroth16Verifier` for the RISC Zero release that the
/// enclave executes: the first four bytes of the digest of its Groth16 verifier parameters
/// (control root, BN254 control ID and verifying key), with which the prover's Groth16 seals
/// begin. The RISC Zero workspace's tests compare it with the pinned crates.
pub const GROTH16_SELECTOR: [u8; 4] = [0xe7, 0x1e, 0x66, 0x20];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VerifyError {
    Seal(ReceiptError),
    /// The signer is not active, or the peer evidence the receipt relies on is too old.
    InactiveSigner(Address),
    /// A TEE-only seal carries trailing bytes.
    TrailingSeal,
    Inner(String),
}

impl fmt::Display for VerifyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Seal(error) => write!(f, "TEE seal: {error}"),
            Self::InactiveSigner(signer) => {
                f.write_str("signer 0x")?;
                signer.iter().try_for_each(|byte| write!(f, "{byte:02x}"))?;
                f.write_str(" is not active, or its receipt relies on stale peer evidence")
            }
            Self::TrailingSeal => f.write_str("TEE-only seal has trailing bytes"),
            Self::Inner(error) => write!(f, "RISC Zero seal: {error}"),
        }
    }
}

impl std::error::Error for VerifyError {}

impl From<ReceiptError> for VerifyError {
    fn from(error: ReceiptError) -> Self {
        Self::Seal(error)
    }
}

/// Recover the signer of `receipt`, which must be active for it.
fn active_signer(
    registry: &Registry,
    receipt: &TeeReceipt,
    now_ms: u64,
) -> Result<Address, VerifyError> {
    let signer = receipt.signer()?;
    if registry.is_active(&signer, receipt.peers, now_ms) {
        Ok(signer)
    } else {
        Err(VerifyError::InactiveSigner(signer))
    }
}

/// `Risc0TeeVerifier.verify(seal, imageId, journalDigest)`: the TEE receipt alone.
pub struct TeeVerifier<'a> {
    pub registry: &'a Registry,
}

impl TeeVerifier<'_> {
    /// # Errors
    /// Fails unless an active signer signed `ReceiptClaim::ok(image_id, journal_digest)`.
    pub fn verify(
        &self,
        seal: &[u8],
        image_id: Digest,
        journal_digest: Digest,
        now_ms: u64,
    ) -> Result<Address, VerifyError> {
        let claim_digest = ok_claim_digest(image_id, journal_digest);
        let (receipt, inner) = TeeReceipt::from_seal(seal, claim_digest)?;
        if !inner.is_empty() {
            return Err(VerifyError::TrailingSeal);
        }
        active_signer(self.registry, &receipt, now_ms)
    }
}

/// `Risc0ZkvmTeeVerifier.verify(seal, imageId, journalDigest)`: TEE receipt AND RISC Zero seal.
pub struct ZkvmTeeVerifier<'a, V> {
    pub registry: &'a Registry,
    pub inner: V,
}

impl<V: InnerVerifier> ZkvmTeeVerifier<'_, V> {
    /// # Errors
    /// Fails unless both factors authenticate `ReceiptClaim::ok(image_id, journal_digest)`.
    pub fn verify(
        &self,
        seal: &[u8],
        image_id: Digest,
        journal_digest: Digest,
        now_ms: u64,
    ) -> Result<Address, VerifyError> {
        let claim_digest = ok_claim_digest(image_id, journal_digest);
        let (receipt, inner) = TeeReceipt::from_seal(seal, claim_digest)?;
        let signer = active_signer(self.registry, &receipt, now_ms)?;
        self.inner
            .verify_integrity(inner, &claim_digest)
            .map_err(VerifyError::Inner)?;
        Ok(signer)
    }
}
