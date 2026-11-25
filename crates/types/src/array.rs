//! Serde for byte arrays longer than serde's built-in 32 bytes, as one byte string.
//!
//! Use with `#[serde(with = "zkvm_tee_types::array")]`. Sequences are also accepted, for
//! self-describing formats that write bytes as a list.
use core::fmt;
use serde::{
    Deserializer, Serializer,
    de::{self, SeqAccess, Visitor},
};

/// # Errors
/// Whatever the serializer returns.
pub fn serialize<S: Serializer, const N: usize>(
    bytes: &[u8; N],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_bytes(bytes)
}

/// # Errors
/// Rejects byte strings and sequences of any other length.
pub fn deserialize<'de, D: Deserializer<'de>, const N: usize>(
    deserializer: D,
) -> Result<[u8; N], D::Error> {
    deserializer.deserialize_bytes(Array::<N>)
}

struct Array<const N: usize>;

impl<'de, const N: usize> Visitor<'de> for Array<N> {
    type Value = [u8; N];

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{N} bytes")
    }

    fn visit_bytes<E: de::Error>(self, bytes: &[u8]) -> Result<[u8; N], E> {
        bytes
            .try_into()
            .map_err(|_| E::invalid_length(bytes.len(), &self))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<[u8; N], A::Error> {
        let mut out = [0_u8; N];
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = seq
                .next_element()?
                .ok_or_else(|| de::Error::invalid_length(i, &self))?;
        }
        if seq.next_element::<u8>()?.is_some() {
            return Err(de::Error::invalid_length(N + 1, &self));
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    struct Wide(#[serde(with = "super")] [u8; 65]);

    #[derive(Serialize)]
    struct Short(#[serde(with = "serde_bytes")] alloc::vec::Vec<u8>);

    #[test]
    fn round_trips_and_rejects_other_lengths() {
        let wide = Wide([7; 65]);
        let bytes = postcard::to_allocvec(&wide).unwrap();
        assert_eq!(bytes.len(), 1 + 65);
        assert_eq!(postcard::from_bytes::<Wide>(&bytes).unwrap(), wide);
        let short = postcard::to_allocvec(&Short(alloc::vec![7; 64])).unwrap();
        assert!(postcard::from_bytes::<Wide>(&short).is_err());
    }
}
