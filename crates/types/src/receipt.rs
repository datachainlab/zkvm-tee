//! TEE receipts: a secp256k1 signature over a claim digest and the peer evidence the claim relies
//! on.
//!
//! ```text
//! peers     = oldest_peer_evidence_ms64
//! message   = keccak256(RECEIPT_DOMAIN || claim_digest || peers)
//! signature = r32 || s32 || v8, low-S, v in {27, 28}        (the `ecrecover` layout)
//! EVM seal  = bytes4(keccak256("zkvm-tee.secp256k1.v1")) || peers || signature || inner seal
//! ```
//! Integers are big-endian. A claim is no fresher than the evidence it relies on, so a verifier
//! applies the key lifetime to the oldest peer document's issue time, as to a signer's own document.
use crate::Digest;
#[cfg(feature = "crypto")]
use crate::{domain, keccak256, labels};
#[cfg(feature = "crypto")]
use alloc::vec::Vec;
use core::fmt;
#[cfg(feature = "crypto")]
use k256::ecdsa::{RecoveryId, Signature, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};

/// `r32 || s32 || v8`.
pub const SIGNATURE_LEN: usize = 65;
/// The [`PeerTimes`] of a claim that relies on no peer.
pub const NO_PEERS: u64 = u64::MAX;
/// The encoded [`PeerTimes`].
#[cfg(feature = "crypto")]
const PEER_TIMES_LEN: usize = 8;
/// Selector, peer time and signature: the part of an EVM seal before the inner seal.
#[cfg(feature = "crypto")]
const SEAL_PREFIX_LEN: usize = 4 + PEER_TIMES_LEN + SIGNATURE_LEN;

/// The peer evidence a claim relies on, through any number of peers: the issue time of the
/// oldest document, [`NO_PEERS`] when the claim relies on no peer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PeerTimes {
    pub oldest_evidence_ms: u64,
}

impl PeerTimes {
    /// The times of a claim that relies on no peer.
    pub const NONE: Self = Self {
        oldest_evidence_ms: NO_PEERS,
    };

    /// The times of a claim that relies on both `self` and `other`.
    #[must_use]
    pub fn min(self, other: Self) -> Self {
        Self {
            oldest_evidence_ms: self.oldest_evidence_ms.min(other.oldest_evidence_ms),
        }
    }

    /// Big-endian `oldest_evidence_ms64`.
    #[must_use]
    pub const fn to_be_bytes(self) -> [u8; 8] {
        self.oldest_evidence_ms.to_be_bytes()
    }

    /// The inverse of [`PeerTimes::to_be_bytes`].
    #[must_use]
    pub const fn from_be_bytes(bytes: &[u8; 8]) -> Self {
        Self {
            oldest_evidence_ms: u64::from_be_bytes(*bytes),
        }
    }
}

/// Ethereum address of a secp256k1 signing key.
pub type Address = [u8; 20];

/// How a TEE receipt is signed and verified.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SignatureScheme {
    /// secp256k1 ECDSA over Keccak-256 messages, verified with `ecrecover`.
    Secp256k1Keccak,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReceiptError {
    SealLength,
    Selector,
    Signature,
    HighS,
    RecoveryId,
}

impl fmt::Display for ReceiptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::SealLength => "seal shorter than selector, peer time and signature",
            Self::Selector => "wrong TEE seal selector",
            Self::Signature => "invalid secp256k1 signature",
            Self::HighS => "high-S signature",
            Self::RecoveryId => "recovery byte must be 27 or 28",
        })
    }
}

impl core::error::Error for ReceiptError {}

/// The message a TEE receipt signs.
#[cfg(feature = "crypto")]
#[must_use]
pub fn message(claim_digest: &Digest, peers: PeerTimes) -> [u8; 32] {
    keccak256(&[
        &domain(labels::RECEIPT),
        claim_digest.as_bytes(),
        &peers.to_be_bytes(),
    ])
}

/// Ethereum address of a secp256k1 key.
/// # Panics
/// Never: the address is the last 20 bytes of a 32-byte digest.
#[cfg(feature = "crypto")]
#[must_use]
pub fn address(key: &VerifyingKey) -> Address {
    let point = key.to_sec1_point(false);
    keccak256(&[&point.as_bytes()[1..]])[12..]
        .try_into()
        .expect("20 bytes")
}

/// `bytes4(keccak256("zkvm-tee.secp256k1.v1"))`.
/// # Panics
/// Never: a Keccak-256 digest has more than 4 bytes.
#[cfg(feature = "crypto")]
#[must_use]
pub fn seal_selector() -> [u8; 4] {
    domain(labels::SEAL_SECP256K1)[..4]
        .try_into()
        .expect("4 bytes")
}

/// A signature over a claim digest by an attested enclave key.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeeReceipt {
    pub scheme: SignatureScheme,
    pub claim_digest: Digest,
    /// The oldest peer evidence that the claim relies on, through any number of peers.
    pub peers: PeerTimes,
    #[serde(with = "crate::array")]
    pub signature: [u8; SIGNATURE_LEN],
}

#[cfg(feature = "crypto")]
impl TeeReceipt {
    #[must_use]
    pub fn sign(key: &SigningKey, claim_digest: Digest, peers: PeerTimes) -> Self {
        // RFC 6979 signatures from k256 are low-S, and their recovery byte is of that form.
        let (signature, recovery) = key.sign_prehash_recoverable(&message(&claim_digest, peers));
        let mut bytes = [0_u8; SIGNATURE_LEN];
        bytes[..64].copy_from_slice(&signature.to_bytes());
        bytes[64] = 27 + recovery.to_byte();
        Self {
            scheme: SignatureScheme::Secp256k1Keccak,
            claim_digest,
            peers,
            signature: bytes,
        }
    }

    /// The address that signed this receipt.
    /// # Errors
    /// Rejects malformed, high-S or unrecoverable signatures.
    pub fn signer(&self) -> Result<Address, ReceiptError> {
        recover(&message(&self.claim_digest, self.peers), &self.signature)
    }

    /// EVM seal: selector, peer time, this signature, then the inner seal (empty for a
    /// TEE-only verifier).
    #[must_use]
    pub fn seal(&self, inner: &[u8]) -> Vec<u8> {
        [
            &seal_selector()[..],
            &self.peers.to_be_bytes(),
            &self.signature,
            inner,
        ]
        .concat()
    }

    /// The receipt over `claim_digest` that an EVM seal carries, and the inner seal after it.
    /// The claim is not in the seal: the verifier computes it.
    /// # Errors
    /// Rejects short seals and other selectors.
    /// # Panics
    /// Never: the length is checked first.
    pub fn from_seal(seal: &[u8], claim_digest: Digest) -> Result<(Self, &[u8]), ReceiptError> {
        if seal.len() < SEAL_PREFIX_LEN {
            return Err(ReceiptError::SealLength);
        }
        let (prefix, inner) = seal.split_at(SEAL_PREFIX_LEN);
        if prefix[..4] != seal_selector() {
            return Err(ReceiptError::Selector);
        }
        let receipt = Self {
            scheme: SignatureScheme::Secp256k1Keccak,
            claim_digest,
            peers: PeerTimes::from_be_bytes(
                prefix[4..4 + PEER_TIMES_LEN].try_into().expect("peer time"),
            ),
            signature: prefix[4 + PEER_TIMES_LEN..].try_into().expect("signature"),
        };
        Ok((receipt, inner))
    }
}

/// `ecrecover` under the `OpenZeppelin` `ECDSA.recover` rules: low-S and `v` in {27, 28}.
/// # Errors
/// Rejects malformed, high-S or unrecoverable signatures.
#[cfg(feature = "crypto")]
pub fn recover(
    prehash: &[u8; 32],
    signature: &[u8; SIGNATURE_LEN],
) -> Result<Address, ReceiptError> {
    let parsed = Signature::from_slice(&signature[..64]).map_err(|_| ReceiptError::Signature)?;
    // Recovery takes either form of `s`, so the high one is refused here.
    if parsed.normalize_s() != parsed {
        return Err(ReceiptError::HighS);
    }
    let recovery = signature[64]
        .checked_sub(27)
        .and_then(RecoveryId::from_byte)
        .filter(|id| !id.is_x_reduced())
        .ok_or(ReceiptError::RecoveryId)?;
    let key = VerifyingKey::recover_from_prehash(prehash, &parsed, recovery)
        .map_err(|_| ReceiptError::Signature)?;
    Ok(address(&key))
}

#[cfg(all(test, feature = "crypto"))]
mod tests {
    use super::*;

    const ISSUED_MS: u64 = 1_800_000_000_000;

    fn key(byte: u8) -> SigningKey {
        SigningKey::from_bytes(&[byte; 32].into()).unwrap()
    }

    #[test]
    fn domains_selector_and_message_are_fixed() {
        assert_eq!(
            domain(labels::RECEIPT),
            keccak256(&[b"zkvm-tee.receipt.v1"])
        );
        assert_eq!(seal_selector(), keccak256(&[b"zkvm-tee.secp256k1.v1"])[..4]);
        // `cast keccak "zkvm-tee.secp256k1.v1"`.
        assert_eq!(seal_selector(), [0x08, 0xa6, 0x91, 0xe6]);
        // `cast keccak $(cast concat-hex $(cast keccak zkvm-tee.receipt.v1) 0x09..09
        // 0x0102030405060708)`.
        let peers = PeerTimes {
            oldest_evidence_ms: 0x0102_0304_0506_0708,
        };
        assert_eq!(
            message(&Digest::from([9_u8; 32]), peers),
            [
                0x02, 0x1e, 0x00, 0x5b, 0xb3, 0x96, 0xe6, 0x53, 0xb6, 0x4a, 0x6c, 0xee, 0xa3, 0xd2,
                0x01, 0xfe, 0x58, 0xc6, 0x3d, 0x03, 0x42, 0x1e, 0x86, 0xd6, 0x01, 0xfe, 0x99, 0x73,
                0x68, 0x1b, 0xc3, 0x96
            ]
        );
        assert_eq!(PeerTimes::from_be_bytes(&peers.to_be_bytes()), peers);
    }

    #[test]
    fn signature_recovers_the_signer_and_seal_round_trips() {
        let key = key(3);
        let claim = Digest::from([9_u8; 32]);
        let receipt = TeeReceipt::sign(
            &key,
            claim,
            PeerTimes {
                oldest_evidence_ms: ISSUED_MS,
            },
        );
        assert_eq!(receipt.signer(), Ok(address(key.verifying_key())));
        let seal = receipt.seal(b"inner");
        assert_eq!(seal.len(), SEAL_PREFIX_LEN + 5);
        assert_eq!(
            TeeReceipt::from_seal(&seal, claim),
            Ok((receipt, &b"inner"[..]))
        );
    }

    /// RFC 6979 leaves a signer no choice of nonce, so a key, a claim and a peer time fix the
    /// signature. These bytes and the signer's address come from another implementation of
    /// secp256k1 and of RFC 6979: a seal does not depend on the library that made it.
    #[test]
    fn a_fixed_key_claim_and_peer_time_give_a_fixed_signature() {
        const SIGNATURE: [u8; SIGNATURE_LEN] = [
            0x96, 0x94, 0xd4, 0xb7, 0x19, 0x78, 0xee, 0x89, 0xe0, 0x2d, 0xd7, 0x50, 0x53, 0x3f,
            0x60, 0xf4, 0x2b, 0xf6, 0x42, 0x01, 0x69, 0x95, 0x74, 0x87, 0x3e, 0x98, 0xc3, 0x2c,
            0x0a, 0x0f, 0x72, 0x1c, 0x39, 0xa9, 0x8f, 0x89, 0x4a, 0x5d, 0xc8, 0xbb, 0xe3, 0xd7,
            0x5b, 0x46, 0x3f, 0x94, 0x20, 0xe6, 0x17, 0x40, 0x09, 0xe3, 0xf4, 0x37, 0xe4, 0x9a,
            0xd5, 0x07, 0x91, 0x8a, 0xbd, 0xcb, 0x51, 0x2f, 0x1b,
        ];
        const SIGNER: Address = [
            0x33, 0x25, 0xa7, 0x84, 0x25, 0xf1, 0x7a, 0x7e, 0x48, 0x7e, 0xb5, 0x66, 0x6b, 0x2b,
            0xfd, 0x93, 0xab, 0xb0, 0x6c, 0x70,
        ];
        let key = key(3);
        let claim = Digest::from([9_u8; 32]);
        let peers = PeerTimes {
            oldest_evidence_ms: ISSUED_MS,
        };
        assert_eq!(address(key.verifying_key()), SIGNER);
        assert_eq!(TeeReceipt::sign(&key, claim, peers).signature, SIGNATURE);
        // The bytes alone give the signer.
        let seal = [&seal_selector()[..], &peers.to_be_bytes(), &SIGNATURE].concat();
        let (receipt, inner) = TeeReceipt::from_seal(&seal, claim).unwrap();
        assert_eq!(inner, [0_u8; 0]);
        assert_eq!(receipt.signer(), Ok(SIGNER));
    }

    #[test]
    fn malformed_signatures_and_seals_are_rejected() {
        let receipt = TeeReceipt::sign(&key(4), Digest::from([1_u8; 32]), PeerTimes::NONE);
        let mut bad_v = receipt.clone();
        bad_v.signature[64] = 1;
        assert_eq!(bad_v.signer(), Err(ReceiptError::RecoveryId));

        // Flip s to n - s: the same point, but OpenZeppelin rejects the high-S form.
        let parsed = Signature::from_slice(&receipt.signature[..64]).unwrap();
        let (r, s) = parsed.split_scalars();
        let high = Signature::from_scalars(r, -*s).unwrap();
        let mut high_s = receipt.clone();
        high_s.signature[..64].copy_from_slice(&high.to_bytes());
        assert_eq!(high_s.signer(), Err(ReceiptError::HighS));

        let mut other = receipt.seal(&[]);
        other[0] ^= 1;
        assert_eq!(
            TeeReceipt::from_seal(&other, receipt.claim_digest),
            Err(ReceiptError::Selector)
        );
        assert_eq!(
            TeeReceipt::from_seal(&other[..SEAL_PREFIX_LEN - 1], receipt.claim_digest),
            Err(ReceiptError::SealLength)
        );

        // The claim and the peer time are signed: changing either recovers another address.
        let mut moved = receipt.clone();
        moved.claim_digest = Digest::from([2_u8; 32]);
        assert_ne!(moved.signer(), receipt.signer());
        let mut older = receipt.clone();
        older.peers.oldest_evidence_ms = ISSUED_MS;
        assert_ne!(older.signer(), receipt.signer());
    }
}
