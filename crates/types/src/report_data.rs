//! Report data: what a piece of platform evidence is for, and the values it binds. A key document
//! names a signing key by its address, by which chains know a signer from `ecrecover`, and nothing
//! more: what the key signs, and how, is fixed by the enclave image, so the measurement names it.
//! Whether the key leaves the enclave sealed is the host's choice at boot and not the image's, so
//! a sealed key's document is of a kind of its own. A claim document binds one claim: enclaves
//! admit a peer's claim by its document alone, with no key. Only the enclave writes report data,
//! so its kind keeps the documents apart. Nitro carries the report data in `user_data`; its
//! `public_key` field is for a key that the document's reader encrypts to, as KMS does with a KMS
//! request's RSA key, and not for a signer's address.
use crate::{Address, Digest, receipt::PeerTimes};
use alloc::{vec, vec::Vec};

/// What a platform binds into its evidence. A verified document's report data is the signed
/// bytes, whatever their kind, which policy checks. The first byte is the kind, no kind is zero,
/// and the kind's values follow, each of a fixed length. The constructors make these:
///
/// ```text
/// key document        = 0x01 || signer_address20
/// sealed key document = 0x02 || signer_address20
/// claim document      = 0x03 || claim_digest32 || oldest_peer_evidence_ms64
/// KMS request         = 0x04
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportData(pub Vec<u8>);

impl ReportData {
    /// The kind of the report data of a key document: of a key that never leaves its enclave.
    pub const KEY_DOCUMENT: u8 = 1;
    /// The kind of the report data of a sealed key's document: of a key that its enclave gave
    /// its host sealed, for a later enclave of the same image to restore.
    pub const SEALED_KEY_DOCUMENT: u8 = 2;
    /// The kind of a claim document's report data.
    pub const CLAIM_DOCUMENT: u8 = 3;
    /// The kind of the report data of a KMS request's document.
    pub const KMS_REQUEST: u8 = 4;

    /// The report data of a key document: its kind, then the signer's 20-byte address.
    #[must_use]
    pub fn key_document(signer: Address) -> Self {
        Self([&[Self::KEY_DOCUMENT][..], &signer].concat())
    }

    /// The report data of a sealed key's document: its kind, then the signer's 20-byte address.
    #[must_use]
    pub fn sealed_key_document(signer: Address) -> Self {
        Self([&[Self::SEALED_KEY_DOCUMENT][..], &signer].concat())
    }

    /// The report data of a claim document: its kind, the claim, and the issue time of the oldest
    /// peer evidence the claim relies on (big-endian). A claim stays true, so an old document
    /// cannot make a false one.
    #[must_use]
    pub fn claim(claim_digest: &Digest, peers: PeerTimes) -> Self {
        Self(
            [
                &[Self::CLAIM_DOCUMENT][..],
                claim_digest.as_bytes(),
                &peers.to_be_bytes(),
            ]
            .concat(),
        )
    }

    /// The report data of the document a KMS request carries: its kind alone. The enclave's
    /// one-time RSA key is in the document's key field.
    #[must_use]
    pub fn kms_request() -> Self {
        Self(vec![Self::KMS_REQUEST])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_is_its_first_byte_then_its_values() {
        assert_eq!(
            (
                ReportData::KEY_DOCUMENT,
                ReportData::SEALED_KEY_DOCUMENT,
                ReportData::CLAIM_DOCUMENT,
                ReportData::KMS_REQUEST
            ),
            (1, 2, 3, 4)
        );
        assert_eq!(
            ReportData::key_document([7; 20]).0,
            [&[1][..], &[7; 20]].concat()
        );
        assert_eq!(
            ReportData::sealed_key_document([7; 20]).0,
            [&[2][..], &[7; 20]].concat()
        );
        let peers = PeerTimes {
            oldest_evidence_ms: 0x0102_0304_0506_0708,
        };
        assert_eq!(
            ReportData::claim(&Digest::from([2_u8; 32]), peers).0,
            [&[3][..], &[2; 32], &[1, 2, 3, 4, 5, 6, 7, 8]].concat()
        );
        assert_eq!(ReportData::kms_request().0, [4]);
    }
}
