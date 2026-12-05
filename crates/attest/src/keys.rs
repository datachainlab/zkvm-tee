use crate::platform::Platform;
use k256::{ecdsa::SigningKey, elliptic_curve::zeroize::Zeroize};
use std::fmt;
use zkvm_tee_types::Evidence;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyError(pub String);

impl fmt::Display for KeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "signing key: {}", self.0)
    }
}

impl std::error::Error for KeyError {}

/// A signing key from a [`KeyProvider`].
pub enum ProvidedKey {
    /// A new key that stays in the enclave: the enclave takes its generation document, a key
    /// document.
    Generated(SigningKey),
    /// A new signing key encrypted by the provider with a KMS data key for the host to store.
    /// The enclave attests this sealing method in its generation document.
    Sealed(SigningKey),
    /// A key restored from storage, with the generation document taken when it was generated.
    /// The enclave takes no new document: it checks that this one is a sealed key's, and that it
    /// names the key and the enclave's own measurement.
    Restored { key: SigningKey, document: Evidence },
}

/// Where an enclave's signing key comes from: the enclave asks once, when it boots. The key never
/// leaves the enclave unsealed.
pub trait KeyProvider {
    /// # Errors
    /// The key cannot be produced.
    fn signing_key(&mut self, platform: &dyn Platform) -> Result<ProvidedKey, KeyError>;
}

/// A fresh key from the operating system RNG at every boot. Every restart needs a new
/// registration; the admitted lifetime bounds how long receipts from a leaked key can be accepted.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ephemeral;

impl KeyProvider for Ephemeral {
    fn signing_key(&mut self, platform: &dyn Platform) -> Result<ProvidedKey, KeyError> {
        Self::generate(platform).map(ProvidedKey::Generated)
    }
}

impl Ephemeral {
    /// A new key from the operating system RNG, once the platform has checked its source.
    /// # Errors
    /// The RNG is not the platform's, or fails.
    pub fn generate(platform: &dyn Platform) -> Result<SigningKey, KeyError> {
        platform
            .check_entropy()
            .map_err(|error| KeyError(error.to_string()))?;
        loop {
            let mut seed = [0_u8; 32];
            getrandom::getrandom(&mut seed).map_err(|error| KeyError(error.to_string()))?;
            let key = SigningKey::from_bytes(&seed.into());
            seed.zeroize();
            // Out-of-range scalars (probability ~2^-128) are drawn again.
            if let Ok(key) = key {
                return Ok(key);
            }
        }
    }
}
