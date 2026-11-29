//! The claim a zkvm-tee receipt signs for an SP1 execution, and SP1's program keys.
//!
//! ```text
//! claim = keccak256(keccak256("zkvm-tee.sp1.claim.v1") || programVKey || sha256(publicValues))
//! ```
//!
//! A parent's `verify_sp1_proof` names a child by its key's digest words (`vk.hash_u32()`) and
//! `sha256(publicValues)`. An SP1 proof of the execution, with exit code 0, shows `programVKey`
//! and `publicValues` to `ISP1Verifier.verifyProof`; SP1's Groth16 verifier keeps 253 bits of
//! `sha256(publicValues)`, the claim all 256. The outer hash and its tag are zkvm-tee's: the tag
//! keeps SP1 claims apart from RISC Zero's, so that both zkVMs share the receipt and seal formats.
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use std::fmt;
use zkvm_tee_types::Digest;

/// The label of the SP1 claim's domain, `keccak256(CLAIM_LABEL)`.
pub const CLAIM_LABEL: &str = "zkvm-tee.sp1.claim.v1";

/// The `KoalaBear` prime, `2^31 - 2^24 + 1`. Every word of a verifying key's digest is below it.
pub const KOALABEAR_PRIME: u32 = 0x7f00_0001;

/// An SP1 program's verifying key as onchain verifiers take it, `programVKey` (`vk.bytes32()`):
/// the key's Poseidon2 digest, eight `KoalaBear` words `w`, as the big-endian BN254 element
/// `w[0]·2^217 + w[1]·2^186 + … + w[7]`. The words are below `2^31`, so the element takes 248
/// bits and the packing is one-to-one.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ProgramVKey(pub [u8; 32]);

/// Bits of a digest word in the packing.
const WORD_BITS: usize = 31;
/// Unused leading bits of the 256-bit packing.
const PAD_BITS: usize = 256 - 8 * WORD_BITS;

impl ProgramVKey {
    /// The key whose digest has these words (`vk.hash_u32()`), if each is a `KoalaBear` element.
    #[must_use]
    pub fn from_words(words: [u32; 8]) -> Option<Self> {
        if words.iter().any(|word| *word >= KOALABEAR_PRIME) {
            return None;
        }
        let mut bytes = [0_u8; 32];
        for (i, word) in words.iter().enumerate() {
            for bit in 0..WORD_BITS {
                if word >> (WORD_BITS - 1 - bit) & 1 == 1 {
                    let at = PAD_BITS + i * WORD_BITS + bit;
                    bytes[at / 8] |= 0x80 >> (at % 8);
                }
            }
        }
        Some(Self(bytes))
    }

    /// The digest's words, as a parent's `verify_sp1_proof` names the program
    /// (`vk.hash_u32()`), if these bytes are a packed key: the leading bits zero and each word a
    /// `KoalaBear` element.
    #[must_use]
    pub fn words(&self) -> Option<[u32; 8]> {
        let bit = |at: usize| u32::from(self.0[at / 8] >> (7 - at % 8) & 1);
        if (0..PAD_BITS).any(|at| bit(at) == 1) {
            return None;
        }
        let mut words = [0_u32; 8];
        for (i, word) in words.iter_mut().enumerate() {
            for b in 0..WORD_BITS {
                *word = *word << 1 | bit(PAD_BITS + i * WORD_BITS + b);
            }
        }
        words
            .iter()
            .all(|word| *word < KOALABEAR_PRIME)
            .then_some(words)
    }
}

impl fmt::Display for ProgramVKey {
    /// `0x` and 64 hex digits, as SP1 prints `vk.bytes32()`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("0x")?;
        self.0.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

impl fmt::Debug for ProgramVKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ProgramVKey({self})")
    }
}

/// `sha256(public_values)`, the public-values digest that an SP1 claim states.
#[must_use]
pub fn public_values_digest(public_values: &[u8]) -> Digest {
    Digest::from(<[u8; 32]>::from(Sha256::digest(public_values)))
}

/// What an SP1 claim states: a program, by its verifying key, ran to exit code 0 and committed
/// public values with this digest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Statement {
    pub program_vkey: ProgramVKey,
    pub public_values_digest: Digest,
}

#[cfg(feature = "claim")]
impl Statement {
    /// The claim digest a receipt signs for this statement.
    #[must_use]
    pub fn claim_digest(&self) -> Digest {
        claim_digest(self.program_vkey, self.public_values_digest)
    }
}

/// `keccak256(keccak256(CLAIM_LABEL) || program_vkey || public_values_digest)`.
#[cfg(feature = "claim")]
#[must_use]
pub fn claim_digest(program_vkey: ProgramVKey, public_values_digest: Digest) -> Digest {
    Digest::from(zkvm_tee_types::keccak256(&[
        &zkvm_tee_types::domain(CLAIM_LABEL),
        &program_vkey.0,
        public_values_digest.as_bytes(),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `vk.bytes32()` and `vk.hash_u32()` of a Guest built with SP1 6.10.0.
    const LEAF_VKEY: &str = "002f428c9dcfce45867e5a341537ab3384c41b710b7256ce291bd27aa6672103";
    const LEAF_WORDS: [u32; 8] = [
        396_445_262,
        1_945_342_305,
        1_338_721_922,
        1_400_550_200,
        639_687_560,
        768_170_808,
        1_379_378_421,
        644_292_867,
    ];

    fn vkey(hex: &str) -> ProgramVKey {
        ProgramVKey(hex::decode(hex).unwrap().try_into().unwrap())
    }

    #[test]
    fn program_keys_pack_their_digest_words_as_sp1_does() {
        assert_eq!(ProgramVKey::from_words(LEAF_WORDS), Some(vkey(LEAF_VKEY)));
        assert_eq!(vkey(LEAF_VKEY).words(), Some(LEAF_WORDS));
        assert_eq!(vkey(LEAF_VKEY).to_string(), format!("0x{LEAF_VKEY}"));
    }

    #[test]
    fn only_packed_keys_have_words() {
        let mut words = LEAF_WORDS;
        words[3] = KOALABEAR_PRIME;
        assert_eq!(ProgramVKey::from_words(words), None);
        let mut leading = vkey(LEAF_VKEY);
        leading.0[0] = 1;
        assert_eq!(leading.words(), None);
        // A word of 2^31 - 1 fits the packing but is not a KoalaBear element.
        let mut wide = [0_u8; 32];
        wide[31] = 0xff;
        wide[30] = 0xff;
        wide[29] = 0xff;
        wide[28] = 0x7f;
        assert_eq!(ProgramVKey(wide).words(), None);
    }

    #[cfg(feature = "claim")]
    #[test]
    fn claim_digest_binds_domain_vkey_and_public_values_digest() {
        let statement = Statement {
            program_vkey: vkey(LEAF_VKEY),
            public_values_digest: public_values_digest(b"public values"),
        };
        let expected = zkvm_tee_types::keccak256(&[
            &zkvm_tee_types::keccak256(&[b"zkvm-tee.sp1.claim.v1"]),
            &statement.program_vkey.0,
            &<[u8; 32]>::from(Sha256::digest(b"public values")),
        ]);
        assert_eq!(statement.claim_digest(), Digest::from(expected));
        // The known answer, which the Solidity tests of `ZkvmTeeSp1Claim` pin too.
        assert_eq!(
            statement.claim_digest().as_bytes(),
            &<[u8; 32]>::try_from(
                hex::decode("51234b7b9dc0bb3fc85924fc2f45d64d0274cb3452f2b585386325b47804fb60")
                    .unwrap()
            )
            .unwrap()
        );
    }
}
