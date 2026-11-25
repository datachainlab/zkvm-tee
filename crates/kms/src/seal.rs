//! A signing key sealed with its data key: AES-256-GCM with a random nonce and the sealed-key
//! domain as associated data, `nonce ‖ ciphertext ‖ tag`. Each data key seals one key.
use k256::elliptic_curve::zeroize::Zeroizing;
use ring::{
    aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, Tag, UnboundKey},
    rand::{SecureRandom, SystemRandom},
};
use std::fmt;
use zkvm_tee_types::{domain, labels};

const TAG_LEN: usize = 16;
/// The length of a sealed 32-byte key.
pub const SEALED_LEN: usize = NONCE_LEN + 32 + TAG_LEN;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SealError {
    Random,
    /// The sealed key is malformed, or does not open under this data key.
    Open,
}

impl fmt::Display for SealError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Random => "no random nonce for the sealed key",
            Self::Open => "the sealed key does not open under its data key",
        })
    }
}

impl std::error::Error for SealError {}

fn cipher(data_key: &[u8; 32]) -> LessSafeKey {
    LessSafeKey::new(UnboundKey::new(&AES_256_GCM, data_key).expect("a 32-byte AES-256 key"))
}

/// Seal `secret` under `data_key`.
/// # Errors
/// No random nonce.
pub fn seal(data_key: &[u8; 32], secret: &[u8; 32]) -> Result<Vec<u8>, SealError> {
    let mut nonce = [0_u8; NONCE_LEN];
    SystemRandom::new()
        .fill(&mut nonce)
        .map_err(|_| SealError::Random)?;
    let mut sealed = Zeroizing::new(*secret);
    let associated = domain(labels::SEALED_KEY);
    let tag = cipher(data_key)
        .seal_in_place_separate_tag(
            Nonce::assume_unique_for_key(nonce),
            Aad::from(&associated[..]),
            &mut sealed[..],
        )
        .map_err(|_| SealError::Open)?;
    Ok([&nonce[..], &sealed[..], tag.as_ref()].concat())
}

/// Open a key sealed under `data_key`.
/// # Errors
/// It is malformed or does not open.
pub fn unseal(data_key: &[u8; 32], sealed: &[u8]) -> Result<Zeroizing<[u8; 32]>, SealError> {
    if sealed.len() != SEALED_LEN {
        return Err(SealError::Open);
    }
    let (nonce, rest) = sealed.split_at(NONCE_LEN);
    let (ciphertext, tag) = rest.split_at(32);
    let mut secret = Zeroizing::new([0_u8; 32]);
    secret.copy_from_slice(ciphertext);
    let tag: [u8; TAG_LEN] = tag.try_into().map_err(|_| SealError::Open)?;
    let associated = domain(labels::SEALED_KEY);
    cipher(data_key)
        .open_in_place_separate_tag(
            Nonce::try_assume_unique_for_key(nonce).map_err(|_| SealError::Open)?,
            Aad::from(&associated[..]),
            Tag::from(tag),
            &mut secret[..],
            0..,
        )
        .map_err(|_| SealError::Open)?;
    Ok(secret)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sealed_key_opens_only_under_its_data_key_unchanged() {
        let sealed = seal(&[1; 32], &[7; 32]).unwrap();
        assert_eq!(sealed.len(), SEALED_LEN);
        assert_eq!(*unseal(&[1; 32], &sealed).unwrap(), [7; 32]);
        assert_ne!(seal(&[1; 32], &[7; 32]).unwrap(), sealed, "a fresh nonce");
        assert_eq!(unseal(&[2; 32], &sealed), Err(SealError::Open));
        for at in [0, NONCE_LEN, SEALED_LEN - 1] {
            let mut changed = sealed.clone();
            changed[at] ^= 1;
            assert_eq!(unseal(&[1; 32], &changed), Err(SealError::Open));
        }
        assert_eq!(unseal(&[1; 32], &sealed[1..]), Err(SealError::Open));
    }
}
