//! KMS's `CiphertextForRecipient`: a CMS `EnvelopedData` (RFC 5652) in BER, whose content is the
//! data key, AES-256-CBC encrypted under a content key that RSAES-OAEP with SHA-256 wraps for the
//! enclave's one-time RSA key.
//!
//! The envelope comes over the enclave's TLS connection to KMS, so it is KMS's; this reader is
//! still strict and bounded. It reads the definite and indefinite lengths of BER, and octet
//! strings in one piece or in segments, which KMS uses.
use aes::Aes256;
use cbc::cipher::{BlockDecryptMut, KeyIvInit, block_padding::Pkcs7};
use k256::elliptic_curve::zeroize::Zeroizing;
use rsa::{Oaep, PrivateKey, sha2::Sha256};

/// 1.2.840.113549.1.7.3
const ENVELOPED_DATA: &[u8] = &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x07, 0x03];
/// 1.2.840.113549.1.7.1
const DATA: &[u8] = &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x07, 0x01];
/// 1.2.840.113549.1.1.7
const RSAES_OAEP: &[u8] = &[0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x07];
/// 2.16.840.1.101.3.4.1.42
const AES_256_CBC: &[u8] = &[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x01, 0x2a];

const SEQUENCE: u8 = 0x30;
const SET: u8 = 0x31;
const OID: u8 = 0x06;
const OCTET_STRING: u8 = 0x04;
const CONSTRUCTED: u8 = 0x20;
const CONTEXT_0: u8 = 0x80;
/// Nesting deeper than an envelope needs is refused.
const MAX_DEPTH: usize = 16;

fn error(what: &str) -> String {
    format!("CiphertextForRecipient: {what}")
}

/// One BER element: its identifier octet and its contents. For an indefinite length, the
/// contents end before the end-of-contents octets.
#[derive(Clone, Copy, Debug)]
struct Element<'a> {
    tag: u8,
    contents: &'a [u8],
}

impl<'a> Element<'a> {
    /// The element at the start of `input`, and what follows it.
    fn read(input: &'a [u8], depth: usize) -> Result<(Self, &'a [u8]), String> {
        if depth > MAX_DEPTH {
            return Err(error("too deep"));
        }
        let (&tag, rest) = input.split_first().ok_or_else(|| error("truncated"))?;
        if tag & 0x1f == 0x1f {
            return Err(error("a high tag number"));
        }
        let (&first, rest) = rest.split_first().ok_or_else(|| error("truncated"))?;
        if first == 0x80 {
            if tag & CONSTRUCTED == 0 {
                return Err(error("an indefinite primitive"));
            }
            let mut inner = rest;
            loop {
                if let [0, 0, after @ ..] = inner {
                    let contents = &rest[..rest.len() - inner.len()];
                    return Ok((Self { tag, contents }, after));
                }
                inner = Self::read(inner, depth + 1)?.1;
            }
        }
        let (length, rest) = if first < 0x80 {
            (usize::from(first), rest)
        } else {
            let count = usize::from(first & 0x7f);
            if count > 4 || rest.len() < count {
                return Err(error("a malformed length"));
            }
            let (octets, rest) = rest.split_at(count);
            let length = octets
                .iter()
                .fold(0_usize, |length, &octet| (length << 8) | usize::from(octet));
            (length, rest)
        };
        if rest.len() < length {
            return Err(error("truncated"));
        }
        let (contents, rest) = rest.split_at(length);
        Ok((Self { tag, contents }, rest))
    }

    /// The elements of a constructed element.
    fn children(&self, depth: usize) -> Result<Vec<Element<'a>>, String> {
        if self.tag & CONSTRUCTED == 0 {
            return Err(error("a primitive where a constructed element belongs"));
        }
        let mut children = Vec::new();
        let mut rest = self.contents;
        while !rest.is_empty() {
            let (child, after) = Self::read(rest, depth + 1)?;
            children.push(child);
            rest = after;
        }
        Ok(children)
    }

    fn expect(self, tag: u8, what: &str) -> Result<Self, String> {
        if self.tag == tag {
            Ok(self)
        } else {
            Err(error(&format!("{what} has tag {:#04x}", self.tag)))
        }
    }

    /// The octets of an octet string with this element's tag number, whole or in segments.
    fn octets(&self, depth: usize) -> Result<Vec<u8>, String> {
        if self.tag & CONSTRUCTED == 0 {
            return Ok(self.contents.to_vec());
        }
        let mut octets = Vec::new();
        for segment in self.children(depth)? {
            if segment.tag & !CONSTRUCTED != OCTET_STRING {
                return Err(error("a segment is not an octet string"));
            }
            octets.extend(segment.octets(depth + 1)?);
        }
        Ok(octets)
    }
}

/// What the enclave needs from the envelope.
#[derive(Debug, PartialEq, Eq)]
struct Envelope {
    wrapped_key: Vec<u8>,
    iv: [u8; 16],
    ciphertext: Vec<u8>,
}

fn parse(envelope: &[u8]) -> Result<Envelope, String> {
    let (content_info, rest) = Element::read(envelope, 0)?;
    if !rest.is_empty() {
        return Err(error("trailing bytes"));
    }
    let [content_type, content] = content_info.expect(SEQUENCE, "ContentInfo")?.children(0)?[..]
    else {
        return Err(error("ContentInfo is not two elements"));
    };
    if content_type.expect(OID, "contentType")?.contents != ENVELOPED_DATA {
        return Err(error("not EnvelopedData"));
    }
    let [enveloped] = content
        .expect(CONSTRUCTED | CONTEXT_0, "content")?
        .children(1)?[..]
    else {
        return Err(error("content is not one element"));
    };
    // version, [0] originatorInfo OPTIONAL, recipientInfos, encryptedContentInfo,
    // [1] unprotectedAttrs OPTIONAL
    let fields = enveloped.expect(SEQUENCE, "EnvelopedData")?.children(2)?;
    let mut fields = fields
        .iter()
        .skip(1)
        .filter(|field| field.tag != CONSTRUCTED | CONTEXT_0);
    let (Some(recipients), Some(encrypted)) = (fields.next(), fields.next()) else {
        return Err(error("EnvelopedData misses its recipients or its content"));
    };
    let [recipient] = recipients.expect(SET, "recipientInfos")?.children(3)?[..] else {
        return Err(error("not one recipient"));
    };
    // version, rid, keyEncryptionAlgorithm, encryptedKey
    let [_, _, algorithm, wrapped_key] = recipient
        .expect(SEQUENCE, "KeyTransRecipientInfo")?
        .children(4)?[..]
    else {
        return Err(error("not a KeyTransRecipientInfo"));
    };
    let algorithm = algorithm
        .expect(SEQUENCE, "keyEncryptionAlgorithm")?
        .children(5)?;
    if algorithm.first().map(|oid| (oid.tag, oid.contents)) != Some((OID, RSAES_OAEP)) {
        return Err(error("the content key is not wrapped with RSAES-OAEP"));
    }
    if wrapped_key.tag & !CONSTRUCTED != OCTET_STRING {
        return Err(error("encryptedKey is not an octet string"));
    }
    let wrapped_key = wrapped_key.octets(5)?;
    // contentType, contentEncryptionAlgorithm, [0] IMPLICIT encryptedContent
    let [content_type, algorithm, ciphertext] = encrypted
        .expect(SEQUENCE, "EncryptedContentInfo")?
        .children(3)?[..]
    else {
        return Err(error("EncryptedContentInfo is not three elements"));
    };
    if content_type.expect(OID, "contentType")?.contents != DATA {
        return Err(error("the content is not data"));
    }
    let [cipher, iv] = algorithm
        .expect(SEQUENCE, "contentEncryptionAlgorithm")?
        .children(4)?[..]
    else {
        return Err(error("contentEncryptionAlgorithm is not two elements"));
    };
    if cipher.expect(OID, "the cipher")?.contents != AES_256_CBC {
        return Err(error("the content is not AES-256-CBC"));
    }
    let iv = iv
        .expect(OCTET_STRING, "the IV")?
        .contents
        .try_into()
        .map_err(|_| error("the IV is not 16 bytes"))?;
    if ciphertext.tag & !CONSTRUCTED != CONTEXT_0 {
        return Err(error("encryptedContent is missing"));
    }
    Ok(Envelope {
        wrapped_key,
        iv,
        ciphertext: ciphertext.octets(4)?,
    })
}

/// The 32-byte data key in `envelope`, for the RSA key `recipient`.
pub fn open(envelope: &[u8], recipient: &PrivateKey) -> Result<Zeroizing<[u8; 32]>, String> {
    let envelope = parse(envelope)?;
    let content_key = Zeroizing::new(
        recipient
            .decrypt(Oaep::<Sha256>::new(), &envelope.wrapped_key)
            .map_err(|_| error("the content key does not unwrap"))?,
    );
    let content_key: &[u8; 32] = content_key[..]
        .try_into()
        .map_err(|_| error("the content key is not 32 bytes"))?;
    let mut buffer = Zeroizing::new(envelope.ciphertext);
    let plaintext = cbc::Decryptor::<Aes256>::new(content_key.into(), &envelope.iv.into())
        .decrypt_padded_mut::<Pkcs7>(&mut buffer)
        .map_err(|_| error("the content does not decrypt"))?;
    let mut data_key = Zeroizing::new([0_u8; 32]);
    if plaintext.len() != 32 {
        return Err(error("the data key is not 32 bytes"));
    }
    data_key.copy_from_slice(plaintext);
    Ok(data_key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    use rsa::pkcs8::DecodePrivateKey;

    /// `openssl cms -encrypt -keyid -aes256 -keyopt rsa_padding_mode:oaep
    /// -keyopt rsa_oaep_md:sha256` of `DATA_KEY` for the test key: DER, definite lengths.
    const OPENSSL: &[u8] = include_bytes!("../tests/data/openssl-envelope.der");
    const OPENSSL_KEY: &[u8] = include_bytes!("../tests/data/openssl-recipient.pk8");
    const DATA_KEY: &[u8; 32] = b"zkvm-tee kms envelope's data key";
    /// A `CiphertextForRecipient` that KMS returned to a teels enclave on EC2 (teels'
    /// `test_cms_extraction_with_real_kms_data`): BER, indefinite lengths. Its RSA key is gone.
    const KMS: &str = include_str!("../tests/data/kms-envelope.b64");

    #[test]
    fn opens_an_envelope_for_its_recipient_only() {
        let recipient = PrivateKey::from_pkcs8_der(OPENSSL_KEY).unwrap();
        assert_eq!(*open(OPENSSL, &recipient).unwrap(), *DATA_KEY);
        let other = PrivateKey::new(&mut os_rng::SysRng, 2048).unwrap();
        assert!(open(OPENSSL, &other).is_err());
        let mut changed = OPENSSL.to_vec();
        let last = changed.len() - 1;
        changed[last] ^= 1;
        assert!(open(&changed, &recipient).is_err());
    }

    #[test]
    fn reads_the_indefinite_lengths_of_kms() {
        let envelope = parse(&STANDARD.decode(KMS.trim()).unwrap()).unwrap();
        assert_eq!(envelope.wrapped_key.len(), 256);
        assert_eq!(
            envelope.ciphertext.len(),
            48,
            "32 bytes and a padding block"
        );
    }

    #[test]
    fn malformed_envelopes_are_refused() {
        let kms = STANDARD.decode(KMS.trim()).unwrap();
        for input in [
            &kms[..kms.len() - 1],
            &kms[..2],
            &[0x30, 0x80, 0x30, 0x80][..],
            &[0x30, 0x84, 0xff, 0xff, 0xff, 0xff][..],
            &[0x1f, 0x00][..],
            &OPENSSL[1..],
        ] {
            assert!(parse(input).is_err());
        }
        let mut nested = vec![0x30, 0x80];
        nested = nested.repeat(64);
        assert!(parse(&nested).is_err());
    }
}
