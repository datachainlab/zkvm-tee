//! Generate or restore an enclave signing key sealed with AWS KMS.
use crate::{
    Connect, KeyArn, Kms, KmsError, Recipient, Signer,
    policy::key_policy,
    seal::{seal, unseal},
};
use k256::{ecdsa::SigningKey, elliptic_curve::zeroize::Zeroizing};
use std::{thread, time::Duration};
use zkvm_tee_attest::{Ephemeral, KeyError, KeyProvider, Platform, ProvidedKey};
pub use zkvm_tee_types::SealedKey as Sealed;
use zkvm_tee_types::{Measurement, address};

/// How many times the data key of a new KMS key is asked for while KMS refuses as it may refuse
/// a key that has not reached all of it, and the wait between two requests.
const NEW_KEY_TRIES: usize = 10;
const NEW_KEY_WAIT: Duration = Duration::from_secs(1);

/// Signing keys sealed under KMS keys that the enclave creates.
/// For a fresh signing key the provider creates a KMS key whose policy is [`key_policy`] for the
/// account and this enclave's PCR0–2 from the key's creation on, and never seals under a key
/// that the host names: such a key could have had another policy until just before, by which
/// KMS still decides for a while. It receives the new key's data key through `GenerateDataKey`
/// inside the enclave, by an attested one-time RSA key; the host stores the result from
/// [`Self::take_generated`]. Restoration uses `Decrypt` on the KMS key that the sealed key names,
/// and returns the original generation document for the enclave runtime to validate, without
/// renewing its age. It checks nothing of that KMS key: the secrecy of a data key was decided
/// when it was made, and a sealed key of the host's making has no generation document of this
/// image.
pub struct KmsKeys<S, C> {
    kms: Kms<S, C>,
    sealed: Option<Sealed>,
    generated: Option<(String, Vec<u8>, Vec<u8>)>,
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

    /// The KMS key's ARN, the wrapped data key and the sealed key of a key generated at boot,
    /// for the host to store with the enclave's generation document.
    pub fn take_generated(&mut self) -> Option<(String, Vec<u8>, Vec<u8>)> {
        self.generated.take()
    }

    /// A data key of the KMS key just created.
    fn new_data_key(
        &mut self,
        key: &KeyArn,
        recipient: &Recipient,
        now_ms: u64,
    ) -> Result<(Vec<u8>, Zeroizing<[u8; 32]>), KmsError> {
        let mut tries = 1;
        loop {
            match self.kms.generate_data_key(key, recipient, now_ms) {
                Err(error) if error.of_a_new_key() && tries < NEW_KEY_TRIES => {
                    tries += 1;
                    thread::sleep(NEW_KEY_WAIT);
                }
                answer => return answer,
            }
        }
    }

    fn provide(&mut self, platform: &dyn Platform) -> Result<ProvidedKey, String> {
        let error = |error: &dyn std::fmt::Display| error.to_string();
        let Measurement::Nitro { pcr0, pcr1, pcr2 } =
            platform.measurement().map_err(|e| error(&e))?
        else {
            return Err("KMS sealing needs a Nitro enclave".into());
        };
        let now_ms = platform.trusted_time().map_err(|e| error(&e))?;
        let recipient = Recipient::new(platform).map_err(|e| error(&e))?;
        match &self.sealed {
            None => {
                let key = Ephemeral::generate(platform).map_err(|e| error(&e))?;
                let signer = address(key.verifying_key());
                let policy = key_policy(self.kms.location().account(), [&pcr0, &pcr1, &pcr2]);
                let description = format!("zkvm-tee sealing key of 0x{}", hex::encode(signer));
                let arn = self
                    .kms
                    .create_key(&policy, &description, now_ms)
                    .map_err(|e| error(&e))?;
                let (data_key, plain) = self
                    .new_data_key(&arn, &recipient, now_ms)
                    .map_err(|e| error(&e))?;
                let mut secret = Zeroizing::new([0_u8; 32]);
                secret.copy_from_slice(&key.to_bytes());
                let sealed = seal(&plain, &secret).map_err(|e| error(&e))?;
                self.generated = Some((arn.as_str().to_owned(), data_key, sealed));
                Ok(ProvidedKey::Sealed(key))
            }
            Some(sealed) => {
                let arn = KeyArn::parse(&sealed.key_arn).map_err(|e| error(&e))?;
                let plain = self
                    .kms
                    .decrypt(&arn, &sealed.data_key, &recipient, now_ms)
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
