//! What a zkvm-tee TEE receipt claims, what binds its signing key, and the platform evidence a
//! verifier checks.
//!
//! A TEE receipt is a secp256k1 signature over `keccak256(RECEIPT_DOMAIN || claim_digest ||
//! oldest_peer_evidence_ms)`. `claim_digest` is a 32-byte [`Digest`] that the zkVM's zkvm-tee
//! crate defines, the value a proof of the same execution
//! authenticates: for RISC Zero, the digest of `ReceiptClaim::ok(image_id, journal)`
//! (`zkvm-tee-risc0`). Nothing here depends on a zkVM. Platform evidence binds the signing key to
//! an enclave measurement, and the image it measures fixes what the key signs. The receipt states
//! that executing the program gives that claim, and that every assumption it names was resolved by
//! a child executed in the same enclave, or by a peer's claim document: evidence of the same
//! measurement that binds the child's claim ([`ClaimBinding`]). Peers use no key; the signing key
//! exists so that chains can check receipts cheaply. The peer time is the issue time of the
//! oldest such document, so a verifier judges the freshness of everything the claim relies on.
//!
//! Everything here is `no_std` + `alloc`, so enclaves, hosts, offchain verifiers and zkVM
//! Guests share one definition. Wire types are always available; the `crypto` feature adds
//! receipt signing/recovery and Keccak-based bindings and measurements.
#![no_std]
extern crate alloc;

pub mod array;
mod binding;
mod digest;
mod evidence;
#[cfg(feature = "crypto")]
mod hash;
mod receipt;

pub use binding::{ClaimBinding, ReportData};
pub use digest::Digest;
pub use evidence::{
    Evidence, Measurement, MeasurementDigest, Pcr, PlatformKind, SealedKey, VerifiedEvidence,
};
#[cfg(feature = "crypto")]
pub use hash::{domain, keccak256};
pub use receipt::{
    Address, NO_PEERS, PeerTimes, ReceiptError, SIGNATURE_LEN, SignatureScheme, TeeReceipt,
};
#[cfg(feature = "crypto")]
pub use receipt::{address, message, recover, seal_selector};

/// ASCII labels of every zkvm-tee hash domain. A domain is `keccak256(label)`.
pub mod labels {
    /// Report-data marker of a key document; its public-key field contains the signer's address.
    pub const KEY_DOCUMENT: &str = "zkvm-tee.key-document.v1";
    /// Claim binding in the report data of a claim document.
    pub const CLAIM_BINDING: &str = "zkvm-tee.claim-binding.v1";
    /// Message a TEE receipt signs.
    pub const RECEIPT: &str = "zkvm-tee.receipt.v1";
    /// EVM seal selector of secp256k1 TEE receipts.
    pub const SEAL_SECP256K1: &str = "zkvm-tee.secp256k1.v1";
    /// Nitro measurement digest (PCR0, PCR1, PCR2).
    pub const MEASUREMENT_NITRO: &str = "zkvm-tee.measurement.nitro.v1";
    /// Report data of the document a KMS request carries: it binds the enclave's one-time RSA
    /// key, not a signing key, so it is evidence of nothing zkvm-tee verifies.
    pub const KMS_RECIPIENT: &str = "zkvm-tee.kms-recipient.v1";
    /// Associated data of a signing key sealed with a KMS data key.
    pub const SEALED_KEY: &str = "zkvm-tee.sealed-key.v1";
}

/// A 32-byte value with hex `Display`, distinct from other 32-byte values by type.
macro_rules! bytes32 {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(
            Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(pub [u8; 32]);

        impl $name {
            #[must_use]
            pub const fn as_bytes(&self) -> &[u8; 32] {
                &self.0
            }
        }

        impl From<[u8; 32]> for $name {
            fn from(bytes: [u8; 32]) -> Self {
                Self(bytes)
            }
        }

        impl core::fmt::Display for $name {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                self.0.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
            }
        }

        impl core::fmt::Debug for $name {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                write!(f, "{}({self})", stringify!($name))
            }
        }
    };
}
pub(crate) use bytes32;
