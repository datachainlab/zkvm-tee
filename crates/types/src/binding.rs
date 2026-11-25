//! Bindings: the 32 bytes of platform evidence that say what the evidence is for.
//!
//! ```text
//! key document  = keccak256("zkvm-tee.key-document.v1"), with the signer's address as the key
//! claim binding = keccak256(CLAIM_BINDING_DOMAIN || claim_digest || oldest_peer_evidence_ms64)
//! ```
//! A key document attests a signing key, which signs receipts that chains check cheaply. It
//! carries the key by its address, as chains know a signer from `ecrecover`, in the platform's
//! key field, and its report data only marks it a key document: what the key signs, and how, is
//! fixed by the enclave image, so the measurement names it. A claim document binds one claim:
//! enclaves admit a peer's claim by its document alone, with no key. The domains keep the two
//! apart. The binding is the whole report data of a document; Nitro carries it in `user_data`.
use crate::bytes32;
#[cfg(feature = "crypto")]
use crate::{Digest, domain, keccak256, labels, receipt::PeerTimes};

bytes32! {
    /// Commits to a claim and the peer evidence it relies on.
    ClaimBinding
}

#[cfg(feature = "crypto")]
impl ClaimBinding {
    #[must_use]
    pub fn new(claim_digest: &Digest, peers: PeerTimes) -> Self {
        Self(keccak256(&[
            &domain(labels::CLAIM_BINDING),
            claim_digest.as_bytes(),
            &peers.to_be_bytes(),
        ]))
    }
}

bytes32! {
    /// What a platform binds into its evidence: the mark of a key document, a claim binding, or
    /// the binding of a KMS request's recipient key.
    ReportData
}

impl ReportData {
    /// The report data of a key document, the same for every key: the key is the document's
    /// public key field, the signer's 20-byte address.
    #[cfg(feature = "crypto")]
    #[must_use]
    pub fn key_document() -> Self {
        Self(domain(labels::KEY_DOCUMENT))
    }

    /// The report data of a claim document. A claim stays true, so an old document cannot make
    /// a false one.
    #[must_use]
    pub const fn claim(binding: &ClaimBinding) -> Self {
        Self(binding.0)
    }

    /// The report data of the document a KMS request carries, binding the enclave's one-time
    /// RSA key (`public_key`, DER). It matches no key document or claim binding.
    #[cfg(feature = "crypto")]
    #[must_use]
    pub fn recipient(public_key: &[u8]) -> Self {
        Self(keccak256(&[&domain(labels::KMS_RECIPIENT), public_key]))
    }
}

#[cfg(all(test, feature = "crypto"))]
mod tests {
    use super::*;

    #[test]
    fn a_key_document_is_marked_by_its_domain() {
        assert_eq!(
            ReportData::key_document().0,
            keccak256(&[b"zkvm-tee.key-document.v1"])
        );
    }

    #[test]
    fn claim_binding_commits_to_claim_and_peer_times() {
        let claim = Digest::from([2_u8; 32]);
        let peers = PeerTimes {
            oldest_evidence_ms: 0x0102_0304_0506_0708,
        };
        let binding = ClaimBinding::new(&claim, peers);
        assert_eq!(
            binding.0,
            keccak256(&[
                &keccak256(&[b"zkvm-tee.claim-binding.v1"]),
                &[2; 32],
                &[1, 2, 3, 4, 5, 6, 7, 8],
            ])
        );
        let others = [
            ClaimBinding::new(&Digest::from([4_u8; 32]), peers),
            ClaimBinding::new(&claim, PeerTimes::NONE),
        ];
        assert!(others.iter().all(|other| *other != binding));
        assert_eq!(ReportData::claim(&binding).0, binding.0);
        assert_ne!(ReportData::claim(&binding), ReportData::key_document());
    }
}
