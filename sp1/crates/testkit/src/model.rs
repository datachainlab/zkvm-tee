//! Rust models of zkvm-tee's SP1 verifiers on a registry: they take the same inputs as the
//! contracts, `ISP1Verifier.verifyProof(programVKey, publicValues, proofBytes)`, and recover
//! signers with the same `ecrecover` rules, so tests exercise the whole path without a chain.
//! The registry's model is `zkvm_tee_registry_model::Registry`. The seals are those of every zkVM
//! (`zkvm_tee_types::TeeReceipt`); only the claim they sign is SP1's.
//!
//! - [`TeeVerifier`] (`Sp1TeeVerifier`): the TEE receipt alone. As a route of an
//!   `SP1VerifierGateway` next to an SP1 verifier, it makes either factor sufficient.
//! - [`ZkvmTeeVerifier`] (`Sp1ZkvmTeeVerifier`): the TEE receipt AND an SP1 proof of the same
//!   statement, `proofBytes = TEE seal || SP1 proof`.
//!
//! Contract role authorization and pause state are outside this model.
use std::fmt;
use zkvm_tee_registry_model::Registry;
use zkvm_tee_sp1::{ProgramVKey, claim_digest, public_values_digest};
use zkvm_tee_types::{Address, ReceiptError, TeeReceipt};

/// The SP1 factor: `ISP1Verifier.verifyProof` of a fixed verifier, such as SP1's
/// `SP1VerifierGroth16` for the circuit of zkvm-tee's SP1 version.
pub trait InnerVerifier {
    /// # Errors
    /// `proof` does not show that the program of `program_vkey` committed `public_values`.
    fn verify_proof(
        &self,
        program_vkey: ProgramVKey,
        public_values: &[u8],
        proof: &[u8],
    ) -> Result<(), String>;
}

/// Model of zkvm-tee's test verifier `MockSp1Verifier`: `proof = selector || programVKey ||
/// sha256(publicValues)`. It checks that both factors name the same statement; it is not a
/// proof. SP1's own `SP1MockVerifier` accepts an empty proof of any statement instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MockSp1Verifier {
    pub selector: [u8; 4],
}

impl MockSp1Verifier {
    #[must_use]
    pub fn proof(&self, program_vkey: ProgramVKey, public_values: &[u8]) -> Vec<u8> {
        [
            &self.selector[..],
            &program_vkey.0,
            public_values_digest(public_values).as_bytes(),
        ]
        .concat()
    }
}

impl InnerVerifier for MockSp1Verifier {
    fn verify_proof(
        &self,
        program_vkey: ProgramVKey,
        public_values: &[u8],
        proof: &[u8],
    ) -> Result<(), String> {
        if proof == self.proof(program_vkey, public_values) {
            Ok(())
        } else {
            Err("mock SP1 proof does not match the statement".into())
        }
    }
}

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
            Self::Inner(error) => write!(f, "SP1 proof: {error}"),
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

/// `Sp1TeeVerifier.verifyProof(programVKey, publicValues, proofBytes)`: the TEE receipt
/// alone.
pub struct TeeVerifier<'a> {
    pub registry: &'a Registry,
}

impl TeeVerifier<'_> {
    /// # Errors
    /// Fails unless `proof_bytes` is exactly an active signer's seal over the claim that the
    /// program of `program_vkey` committed `public_values`.
    pub fn verify_proof(
        &self,
        program_vkey: ProgramVKey,
        public_values: &[u8],
        proof_bytes: &[u8],
        now_ms: u64,
    ) -> Result<Address, VerifyError> {
        let claim = claim_digest(program_vkey, public_values_digest(public_values));
        let (receipt, inner) = TeeReceipt::from_seal(proof_bytes, claim)?;
        if !inner.is_empty() {
            return Err(VerifyError::TrailingSeal);
        }
        active_signer(self.registry, &receipt, now_ms)
    }
}

/// `Sp1ZkvmTeeVerifier.verifyProof(programVKey, publicValues, proofBytes)`: TEE receipt AND SP1
/// proof.
pub struct ZkvmTeeVerifier<'a, V> {
    pub registry: &'a Registry,
    pub inner: V,
}

impl<V: InnerVerifier> ZkvmTeeVerifier<'_, V> {
    /// # Errors
    /// Fails unless an active signer's seal over the claim and the SP1 proof after it both show
    /// that the program of `program_vkey` committed `public_values`.
    pub fn verify_proof(
        &self,
        program_vkey: ProgramVKey,
        public_values: &[u8],
        proof_bytes: &[u8],
        now_ms: u64,
    ) -> Result<Address, VerifyError> {
        let claim = claim_digest(program_vkey, public_values_digest(public_values));
        let (receipt, inner) = TeeReceipt::from_seal(proof_bytes, claim)?;
        let signer = active_signer(self.registry, &receipt, now_ms)?;
        self.inner
            .verify_proof(program_vkey, public_values, inner)
            .map_err(VerifyError::Inner)?;
        Ok(signer)
    }
}
