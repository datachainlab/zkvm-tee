//! Generate or restore an enclave signing key sealed with AWS KMS.
use crate::{
    Connect, Kms, Recipient, Signer,
    policy::{check_metadata, check_policy, key_policy},
    seal::{seal, unseal},
};
use k256::{ecdsa::SigningKey, elliptic_curve::zeroize::Zeroizing};
use zkvm_tee_attest::{Ephemeral, KeyError, KeyProvider, Platform, ProvidedKey};
use zkvm_tee_types::Measurement;
pub use zkvm_tee_types::SealedKey as Sealed;

/// Signing keys sealed under a KMS policy bound to this enclave's PCR0–2.
/// The provider checks KMS metadata and the exact [`key_policy`] for the key's account,
/// then uses an attested one-time RSA key to receive each data key inside the enclave.
/// A fresh signing key gets its own data key through `GenerateDataKey`; the host stores the
/// encrypted result from [`Self::take_generated`]. Restoration uses `Decrypt` and returns the
/// original generation document for the enclave runtime to validate, without renewing its age.
pub struct KmsKeys<S, C> {
    kms: Kms<S, C>,
    sealed: Option<Sealed>,
    generated: Option<(Vec<u8>, Vec<u8>)>,
}

impl<S: Signer, C: Connect> KmsKeys<S, C> {
    #[must_use]
    pub fn new(kms: Kms<S, C>, sealed: Option<Sealed>) -> Self {
        Self {
            kms,
            sealed,
            generated: None,
        }
    }

    /// The data key and the sealed key of a key generated at boot, for the host to store with
    /// the enclave's generation document.
    pub fn take_generated(&mut self) -> Option<(Vec<u8>, Vec<u8>)> {
        self.generated.take()
    }

    fn provide(&mut self, platform: &dyn Platform) -> Result<ProvidedKey, String> {
        let error = |error: &dyn std::fmt::Display| error.to_string();
        let Measurement::Nitro { pcr0, pcr1, pcr2 } =
            platform.measurement().map_err(|e| error(&e))?
        else {
            return Err("KMS sealing needs a Nitro enclave".into());
        };
        let now_ms = platform.trusted_time().map_err(|e| error(&e))?;
        check_metadata(&self.kms.describe_key(now_ms).map_err(|e| error(&e))?)
            .map_err(|e| error(&e))?;
        let expected = key_policy(self.kms.arn().account(), [&pcr0, &pcr1, &pcr2]);
        check_policy(
            &self.kms.key_policy(now_ms).map_err(|e| error(&e))?,
            &expected,
        )
        .map_err(|e| error(&e))?;
        let recipient = Recipient::new(platform).map_err(|e| error(&e))?;
        match &self.sealed {
            None => {
                let key = Ephemeral::generate(platform).map_err(|e| error(&e))?;
                let (data_key, plain) = self
                    .kms
                    .generate_data_key(&recipient, now_ms)
                    .map_err(|e| error(&e))?;
                let mut secret = Zeroizing::new([0_u8; 32]);
                secret.copy_from_slice(&key.to_bytes());
                let sealed = seal(&plain, &secret).map_err(|e| error(&e))?;
                self.generated = Some((data_key, sealed));
                Ok(ProvidedKey::Generated(key))
            }
            Some(sealed) => {
                let plain = self
                    .kms
                    .decrypt(&sealed.data_key, &recipient, now_ms)
                    .map_err(|e| error(&e))?;
                let secret = unseal(&plain, &sealed.key).map_err(|e| error(&e))?;
                let key = SigningKey::from_slice(&secret[..])
                    .map_err(|_| "the sealed key is not a secp256k1 key")?;
                Ok(ProvidedKey::Restored {
                    key,
                    document: sealed.document.clone(),
                })
            }
        }
    }
}

impl<S: Signer, C: Connect> KeyProvider for KmsKeys<S, C> {
    fn signing_key(&mut self, platform: &dyn Platform) -> Result<ProvidedKey, KeyError> {
        self.provide(platform).map_err(KeyError)
    }
}
