//! AWS KMS sealing of zkvm-tee enclave signing keys.
//!
//! An enclave seals its signing key with a data key of its own. It creates a KMS key for it
//! (`CreateKey`) whose policy, from the key's creation on, releases data keys only to a document
//! with the enclave's PCR0–2. KMS generates the data key (`GenerateDataKey`), under an encryption
//! context that only sealing uses, and returns it encrypted to a one-time RSA key that such a
//! document binds (`Recipient`). The host stores the KMS key's ARN, the wrapped data key, the
//! sealed signing key and the key's generation document; a later boot of the same image unwraps
//! the data key (`Decrypt`), opens the signing key and returns the stored document, on any
//! instance of the account.
//!
//! - [`policy`]: the key policy an enclave gives its KMS key, and the key metadata it requires.
//! - `sigv4` (feature `signer`): the host signs each request with its AWS credentials, which
//!   never enter the enclave.
//! - `Kms` and `KmsKeys` (feature `enclave`): the enclave builds each request, checks the
//!   host's signed headers, and sends it over its own TLS connection to KMS, so the host can
//!   change neither the request nor the response. The data key never leaves the enclave unwrapped.
mod arn;
#[cfg(feature = "signer")]
pub mod json;
pub mod policy;
#[cfg(feature = "signer")]
pub mod sigv4;

#[cfg(feature = "enclave")]
mod amazon_roots;
#[cfg(feature = "enclave")]
mod client;
#[cfg(feature = "enclave")]
mod cms;
#[cfg(feature = "enclave")]
mod provider;
#[cfg(feature = "enclave")]
mod seal;

pub use arn::{ArnError, KeyArn, Location, is_region};
#[cfg(feature = "enclave")]
pub use client::{Connect, Kms, KmsError, Recipient, Signer};
#[cfg(feature = "enclave")]
pub use provider::{KmsKeys, Sealed};
#[cfg(feature = "enclave")]
pub use seal::{SealError, seal, unseal};

/// The content type of KMS's JSON API.
pub const CONTENT_TYPE: &str = "application/x-amz-json-1.1";

/// The KMS operations an enclave calls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Operation {
    CreateKey,
    GenerateDataKey,
    Decrypt,
}

impl Operation {
    pub const ALL: [Self; 3] = [Self::CreateKey, Self::GenerateDataKey, Self::Decrypt];

    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::CreateKey => "CreateKey",
            Self::GenerateDataKey => "GenerateDataKey",
            Self::Decrypt => "Decrypt",
        }
    }

    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|operation| operation.name() == name)
    }

    /// The `X-Amz-Target` header.
    #[must_use]
    pub fn target(self) -> String {
        format!("TrentService.{}", self.name())
    }
}
