//! Platform evidence and measurements, independent of any one TEE.
use crate::{binding::ReportData, bytes32};
#[cfg(feature = "crypto")]
use crate::{domain, keccak256, labels};
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// The TEE that issued a piece of evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum PlatformKind {
    /// AWS Nitro Enclaves (NSM attestation document); simulated enclaves make the same documents
    /// under a root of their own.
    Nitro,
}

/// A platform document, opaque until the verifier for its kind parses it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Evidence {
    pub kind: PlatformKind,
    #[serde(with = "serde_bytes")]
    pub document: Vec<u8>,
}

/// A signing key sealed with its own KMS data key, which the host stores.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SealedKey {
    /// KMS's `CiphertextBlob` of the data key.
    #[serde(with = "serde_bytes")]
    pub data_key: Vec<u8>,
    /// The signing key, encrypted with the data key (AES-256-GCM).
    #[serde(with = "serde_bytes")]
    pub key: Vec<u8>,
    /// The key's generation document, which a restored enclave returns instead of a new one.
    pub document: Evidence,
}

/// A Nitro PCR (SHA-384).
pub type Pcr = [u8; 48];

/// What evidence reports about the enclave code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Measurement {
    /// PCR0 (enclave image), PCR1 (kernel and bootstrap), PCR2 (application).
    Nitro {
        #[serde(with = "crate::array")]
        pcr0: Pcr,
        #[serde(with = "crate::array")]
        pcr1: Pcr,
        #[serde(with = "crate::array")]
        pcr2: Pcr,
    },
}

bytes32! {
    /// Platform-tagged digest of a measurement. Policies and registries list measurements by
    /// this digest, so they do not depend on each platform's structure.
    MeasurementDigest
}

impl Measurement {
    #[cfg(feature = "crypto")]
    #[must_use]
    pub fn digest(&self) -> MeasurementDigest {
        MeasurementDigest(match self {
            Self::Nitro { pcr0, pcr1, pcr2 } => {
                keccak256(&[&domain(labels::MEASUREMENT_NITRO), pcr0, pcr1, pcr2])
            }
        })
    }

    /// The platform this measurement belongs to.
    #[must_use]
    pub const fn kind(&self) -> PlatformKind {
        match self {
            Self::Nitro { .. } => PlatformKind::Nitro,
        }
    }
}

/// Evidence after its platform verifier checked the signature, certificate chain and format.
/// Policy (measurement, debug, freshness) is checked separately.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedEvidence {
    pub kind: PlatformKind,
    pub measurement: Measurement,
    pub report_data: ReportData,
    /// The document's public key field, if the platform has one. A key document puts its
    /// signer's address there, and `report_data` marks it a key document.
    pub public_key: Option<Vec<u8>>,
    /// Platform-signed issue time (Unix milliseconds).
    pub issued_at_ms: u64,
    /// End of the validity of the evidence's certificates, if any.
    pub not_after_ms: Option<u64>,
}

#[cfg(all(test, feature = "crypto"))]
mod tests {
    use super::*;

    #[test]
    fn measurement_digests_are_tagged_by_platform() {
        let nitro = Measurement::Nitro {
            pcr0: [1; 48],
            pcr1: [2; 48],
            pcr2: [3; 48],
        };
        assert_eq!(
            nitro.digest().0,
            keccak256(&[
                &keccak256(&[b"zkvm-tee.measurement.nitro.v1"]),
                &[1; 48],
                &[2; 48],
                &[3; 48]
            ])
        );
        assert_eq!(nitro.kind(), PlatformKind::Nitro);
        let wire = postcard::to_allocvec(&nitro).unwrap();
        assert_eq!(postcard::from_bytes::<Measurement>(&wire).unwrap(), nitro);
    }
}
