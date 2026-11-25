//! [`Digest`]: a 32-byte digest, independent of any zkVM.
use core::{cmp::Ordering, fmt};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A 32-byte digest: the claim digest a receipt signs and a claim binding commits to, or a
/// zkVM's 32-byte program identity or output digest.
///
/// Its encoding and order are those of RISC Zero's `Digest`, eight little-endian 32-bit words:
/// zkvm-tee's messages encode a digest, and order sets of digests, exactly as RISC Zero's type
/// does. Equality and hashing are by bytes, which agrees with that order: two digests are equal
/// exactly when they compare equal.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Digest([u8; 32]);

/// The derived encoding of RISC Zero's `Digest`: a newtype struct around `[u32; 8]`.
#[derive(Serialize, Deserialize)]
#[serde(rename = "Digest")]
struct Words([u32; 8]);

impl Digest {
    /// All zeros.
    pub const ZERO: Self = Self([0; 32]);

    #[must_use]
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// The digest whose bytes are `words`, each little-endian.
    #[must_use]
    pub const fn from_words(words: [u32; 8]) -> Self {
        let mut bytes = [0; 32];
        let mut i = 0;
        while i < 32 {
            bytes[i] = words[i / 4].to_le_bytes()[i % 4];
            i += 1;
        }
        Self(bytes)
    }

    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// The bytes as eight little-endian 32-bit words.
    #[must_use]
    pub fn to_words(&self) -> [u32; 8] {
        let mut words = [0; 8];
        for (word, bytes) in words.iter_mut().zip(self.0.as_chunks::<4>().0) {
            *word = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        }
        words
    }
}

impl From<[u8; 32]> for Digest {
    fn from(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
}

/// Little-endian words, as a RISC Zero image ID is written in Rust (`[u32; 8]`).
impl From<[u32; 8]> for Digest {
    fn from(words: [u32; 8]) -> Self {
        Self::from_words(words)
    }
}

impl From<Digest> for [u8; 32] {
    fn from(digest: Digest) -> Self {
        digest.0
    }
}

impl TryFrom<&[u8]> for Digest {
    type Error = core::array::TryFromSliceError;

    fn try_from(bytes: &[u8]) -> Result<Self, Self::Error> {
        bytes.try_into().map(Self)
    }
}

impl AsRef<[u8]> for Digest {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl AsRef<[u8; 32]> for Digest {
    fn as_ref(&self) -> &[u8; 32] {
        &self.0
    }
}

/// By the little-endian words, as RISC Zero orders its digests.
impl Ord for Digest {
    fn cmp(&self, other: &Self) -> Ordering {
        self.to_words().cmp(&other.to_words())
    }
}

impl PartialOrd for Digest {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Lowercase hex of the bytes.
impl fmt::Display for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

impl fmt::Debug for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Digest({self})")
    }
}

impl Serialize for Digest {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Words(self.to_words()).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Digest {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Words::deserialize(deserializer).map(|Words(words)| Self::from_words(words))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::{format, string::ToString};

    #[test]
    fn words_are_little_endian() {
        let digest = Digest::from_words([1, 2, 3, 4, 5, 6, 7, 0x0a0b_0c0d]);
        assert_eq!(&digest.as_bytes()[..8], &[1, 0, 0, 0, 2, 0, 0, 0]);
        assert_eq!(&digest.as_bytes()[28..], &[0x0d, 0x0c, 0x0b, 0x0a]);
        assert_eq!(digest.to_words(), [1, 2, 3, 4, 5, 6, 7, 0x0a0b_0c0d]);
        assert_eq!(Digest::from([1_u32, 2, 3, 4, 5, 6, 7, 0x0a0b_0c0d]), digest);
        assert_eq!(Digest::from(<[u8; 32]>::from(digest)), digest);
        assert_eq!(Digest::try_from(&digest.as_bytes()[..]).ok(), Some(digest));
        assert!(Digest::try_from(&digest.as_bytes()[1..]).is_err());
    }

    #[test]
    fn encodes_as_eight_words_and_orders_by_them() {
        let digest = Digest::from_words([1, 2, 3, 4, 5, 6, 7, 300]);
        let wire = postcard::to_allocvec(&digest).unwrap();
        assert_eq!(wire, [1, 2, 3, 4, 5, 6, 7, 0xac, 0x02]);
        assert_eq!(postcard::from_bytes::<Digest>(&wire).unwrap(), digest);
        // Word order, not byte order: the first word of `low` is 1, that of `high` 2^24.
        let mut low = [0; 32];
        low[0] = 1;
        let mut high = [0; 32];
        high[3] = 1;
        assert!(Digest::from(low) < Digest::from(high));
        assert!(low > high);
    }

    #[test]
    fn displays_its_bytes_in_hex() {
        let mut bytes = [0; 32];
        bytes[0] = 0xab;
        bytes[31] = 0x01;
        let digest = Digest::from(bytes);
        let hex = format!("ab{}01", "00".repeat(30));
        assert_eq!(digest.to_string(), hex);
        assert_eq!(format!("{digest:?}"), format!("Digest({hex})"));
        assert_eq!(Digest::ZERO, Digest::default());
    }
}
