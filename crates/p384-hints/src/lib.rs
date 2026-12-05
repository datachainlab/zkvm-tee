//! The P-384 hints of base/nitro-validator's hinted ECDSA verifier: the modular inverses that its
//! verification of a signature takes, in the order it takes them, each 48 bytes big-endian. They
//! are what nitro-validator's reference generator (`tools/p384_hints.js`) and its Solidity
//! collector compute, which `contracts/integration` checks; the functions below follow the
//! reference functions named in parentheses. The verifier checks each inverse before it uses it,
//! so a wrong hint makes the call revert: hints decide whether a call lands, never what it
//! accepts.
use core::fmt;
use p384::{
    AffinePoint, FieldBytes, NistP384, Scalar, Sec1Point,
    elliptic_curve::{
        PrimeField as _,
        hazmat::FieldArithmetic,
        ops::Reduce,
        sec1::{FromSec1Point as _, ToSec1Point as _},
        subtle::ConstantTimeEq as _,
    },
};
use sha2::{Digest as _, Sha384};

/// An element of P-384's base field, which the curve's crate names only through this trait. The
/// verifier's affine formulas take the coordinates themselves, and the hints are their inverses.
type FieldElement = <NistP384 as FieldArithmetic>::FieldElement;

/// Why a signature has no hints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A signature or public key that is not 96 bytes, or a hash longer than 48.
    Length,
    /// A certificate that is not the DER that the verifier reads.
    Certificate(&'static str),
    /// `r` or `s` is not in `(0, n)`.
    ScalarBounds,
    /// The public key is not a point of P-384 with nonzero coordinates.
    PublicKey,
    /// The signature does not verify.
    Signature,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length => {
                f.write_str("a signature and a public key have 96 bytes, and a hash at most 48")
            }
            Self::Certificate(what) => write!(f, "a malformed certificate: {what}"),
            Self::ScalarBounds => f.write_str("the signature is out of the scalar bounds"),
            Self::PublicKey => f.write_str("the public key is not on P-384"),
            Self::Signature => f.write_str("the signature does not verify"),
        }
    }
}

impl std::error::Error for Error {}

/// The hints for `certificate`'s signature by its issuer's key, `parent_key` (`x ‖ y`, 96 bytes,
/// as `CertManager` stores it).
/// # Errors
/// The certificate is malformed, or its signature does not verify under `parent_key`.
pub fn certificate(certificate: &[u8], parent_key: &[u8]) -> Result<Vec<u8>, Error> {
    let (hash, signed) = certificate_signature(certificate)?;
    signature(&hash, &signed, parent_key)
}

/// The hints for `signature` (`r ‖ s`, 96 bytes) of the SHA-384 `hash` by `key` (`x ‖ y`, 96
/// bytes) (`collectVerifyHints`).
/// # Errors
/// An input has the wrong length, or the signature does not verify.
pub fn signature(hash: &[u8], signature: &[u8], key: &[u8]) -> Result<Vec<u8>, Error> {
    if signature.len() != 96 || key.len() != 96 || hash.len() > 48 {
        return Err(Error::Length);
    }
    let (Some(r), Some(s)) = (scalar(&signature[..48]), scalar(&signature[48..])) else {
        return Err(Error::ScalarBounds);
    };
    let key = Point::on_curve(&key[..48], &key[48..]).ok_or(Error::PublicKey)?;
    let mut padded = FieldBytes::default();
    padded[48 - hash.len()..].copy_from_slice(hash);
    let hash = <Scalar as Reduce<FieldBytes>>::reduce(&padded);

    // The verifier divides `hash` and `r` by `s`, and takes a hint for each division: the same
    // inverse, twice.
    let inverse = Option::<Scalar>::from(s.invert()).ok_or(Error::Signature)?;
    let mut hints = Hints(Vec::new());
    let u1 = hints.divide_scalar(&hash, &inverse);
    let u2 = hints.divide_scalar(&r, &inverse);
    let table = hints.table(key)?;
    let sum = hints.multiply(&table, &u1.to_bytes(), &u2.to_bytes())?;
    let x = <Scalar as Reduce<FieldBytes>>::reduce(&sum.x.to_bytes());
    if bool::from(x.ct_eq(&r)) {
        Ok(hints.0)
    } else {
        Err(Error::Signature)
    }
}

/// A scalar `0 < k < n` of 48 bytes, or none.
fn scalar(bytes: &[u8]) -> Option<Scalar> {
    Option::<Scalar>::from(Scalar::from_repr(field_bytes(bytes)))
        .filter(|k| !bool::from(k.is_zero()))
}

/// 48 bytes as a field's bytes.
fn field_bytes(bytes: &[u8]) -> FieldBytes {
    <[u8; 48]>::try_from(bytes).expect("48 bytes").into()
}

fn is_zero(element: &FieldElement) -> bool {
    bool::from(element.is_zero())
}

/// The curve's `a`, `-3`.
const A: FieldElement = FieldElement::from_u64(3).neg();

/// A point of the verifier's affine arithmetic, where `(0, 0)` stands for the point at infinity.
#[derive(Clone, Copy)]
struct Point {
    x: FieldElement,
    y: FieldElement,
}

impl Point {
    const INFINITY: Self = Self {
        x: FieldElement::ZERO,
        y: FieldElement::ZERO,
    };

    /// The point `(x, y)` of P-384 if neither coordinate is zero, which the verifier refuses
    /// (`isOnCurve`).
    fn on_curve(x: &[u8], y: &[u8]) -> Option<Self> {
        let encoded = Sec1Point::from_affine_coordinates(&field_bytes(x), &field_bytes(y), false);
        AffinePoint::from_sec1_point(&encoded).into_option()?;
        let x = Option::<FieldElement>::from(FieldElement::from_bytes(&field_bytes(x)))?;
        let y = Option::<FieldElement>::from(FieldElement::from_bytes(&field_bytes(y)))?;
        (!is_zero(&x) && !is_zero(&y)).then_some(Self { x, y })
    }

    fn generator() -> Self {
        let encoded = AffinePoint::GENERATOR.to_sec1_point(false);
        let (x, y) = (
            encoded.x().expect("affine"),
            encoded.y().expect("uncompressed"),
        );
        Self::on_curve(x, y).expect("the generator is on P-384")
    }
}

/// The inverses taken so far, in order. A zero denominator has no inverse, so the verifier would
/// refuse it too.
struct Hints(Vec<u8>);

impl Hints {
    /// `a / b` modulo `n`, from `b`'s inverse, which is the hint.
    fn divide_scalar(&mut self, a: &Scalar, inverse: &Scalar) -> Scalar {
        self.0.extend_from_slice(&inverse.to_bytes());
        *a * *inverse
    }

    /// `a / b` modulo `p` (`modDiv`).
    fn divide(&mut self, a: &FieldElement, b: &FieldElement) -> Result<FieldElement, Error> {
        let inverse = Option::<FieldElement>::from(b.invert()).ok_or(Error::Signature)?;
        self.0.extend_from_slice(&inverse.to_bytes());
        Ok(a.multiply(&inverse))
    }

    /// `2 · (x, y)`, along the tangent.
    fn tangent(&mut self, x: &FieldElement, y: &FieldElement) -> Result<Point, Error> {
        let slope = x.square().multiply(&FieldElement::from_u64(3)).add(&A);
        let slope = self.divide(&slope, &y.double())?;
        let x2 = slope.square().sub(x).sub(x);
        let y2 = x.sub(&x2).multiply(&slope).sub(y);
        Ok(Point { x: x2, y: y2 })
    }

    /// `2P` (`twiceAffine`).
    fn twice(&mut self, point: Point) -> Result<Point, Error> {
        if is_zero(&point.x) || is_zero(&point.y) {
            return Ok(Point::INFINITY);
        }
        self.tangent(&point.x, &point.y)
    }

    /// `8P` (`twice3Affine`): the verifier checks only `y` between the doublings.
    fn twice3(&mut self, point: Point) -> Result<Point, Error> {
        if is_zero(&point.x) || is_zero(&point.y) {
            return Ok(Point::INFINITY);
        }
        let second = self.tangent(&point.x, &point.y)?;
        if is_zero(&second.y) {
            return Ok(Point::INFINITY);
        }
        let fourth = self.tangent(&second.x, &second.y)?;
        if is_zero(&fourth.y) {
            return Ok(Point::INFINITY);
        }
        self.tangent(&fourth.x, &fourth.y)
    }

    /// `P + Q`, along the chord through them (`addAffine`).
    fn add(&mut self, p: Point, q: Point) -> Result<Point, Error> {
        match (is_zero(&p.x), is_zero(&q.x)) {
            (true, true) => return Ok(Point::INFINITY),
            (true, false) => return Ok(q),
            (false, true) => return Ok(p),
            (false, false) => {}
        }
        if bool::from(p.x.ct_eq(&q.x)) {
            return if bool::from(p.y.ct_eq(&q.y)) {
                self.twice(p)
            } else {
                Ok(Point::INFINITY)
            };
        }
        let slope = self.divide(&p.y.sub(&q.y), &p.x.sub(&q.x))?;
        let x3 = slope.square().sub(&p.x).sub(&q.x);
        let y3 = p.x.sub(&x3).multiply(&slope).sub(&p.y);
        Ok(Point { x: x3, y: y3 })
    }

    /// The table of `i·G + j·K` for `0 ≤ i, j < 8`, at `i << 3 | j` (`precomputePointsTable`).
    fn table(&mut self, key: Point) -> Result<[Point; 64], Error> {
        let generator = Point::generator();
        let mut points = [Point::INFINITY; 64];
        points[0x01] = key;
        points[0x08] = generator;
        for i in 0..8 {
            for j in 0..8 {
                if i + j < 2 {
                    continue;
                }
                points[(i << 3) | j] = if i == 0 {
                    self.add(points[j - 1], key)?
                } else {
                    self.add(points[((i - 1) << 3) | j], generator)?
                };
            }
        }
        Ok(points)
    }

    /// `u1·G + u2·K` by 3-bit windows over the table (`doubleScalarMultiplication`): the top 128
    /// bits as the verifier's 185-bit half, then the low 256 bits.
    fn multiply(
        &mut self,
        table: &[Point; 64],
        u1: &FieldBytes,
        u2: &FieldBytes,
    ) -> Result<Point, Error> {
        let window = |from, count| (bits(u1, from, count) << 3) | bits(u2, from, count);
        let mut point = self.twice(Point::INFINITY)?;
        point = self.add_window(table, point, window(256 + 183, 3))?;
        for shift in (0..=180).rev().step_by(3) {
            point = self.twice3(point)?;
            point = self.add_window(table, point, window(256 + shift, 3))?;
        }
        point = self.twice(point)?;
        point = self.add_window(table, point, window(255, 1))?;
        for shift in (0..=252).rev().step_by(3) {
            point = self.twice3(point)?;
            point = self.add_window(table, point, window(shift, 3))?;
        }
        Ok(point)
    }

    fn add_window(
        &mut self,
        table: &[Point; 64],
        point: Point,
        mask: usize,
    ) -> Result<Point, Error> {
        if mask == 0 {
            Ok(point)
        } else {
            self.add(table[mask], point)
        }
    }
}

/// The `count` bits of the 384-bit big-endian `bytes` from bit `from` (bit 0 the lowest); bits
/// above the 384th are zero.
fn bits(bytes: &FieldBytes, from: usize, count: usize) -> usize {
    (from..from + count)
        .filter(|&bit| bit < 384 && (bytes[47 - bit / 8] >> (bit % 8)) & 1 == 1)
        .map(|bit| 1 << (bit - from))
        .sum()
}

/// A DER element: its tag, and where it starts, its content starts and it ends.
struct Der {
    tag: u8,
    start: usize,
    content: usize,
    end: usize,
}

/// The DER element at `start` of `bytes`, with a length of at most four bytes (`readAsn1`).
fn der(bytes: &[u8], start: usize) -> Result<Der, Error> {
    let tag = *bytes.get(start).ok_or(Error::Certificate("truncated"))?;
    let first = *bytes
        .get(start + 1)
        .ok_or(Error::Certificate("truncated"))?;
    let (length, header) = if first < 0x80 {
        (usize::from(first), 2)
    } else {
        let count = usize::from(first & 0x7f);
        if !(1..=4).contains(&count) {
            return Err(Error::Certificate("an unsupported DER length"));
        }
        let length = bytes
            .get(start + 2..start + 2 + count)
            .ok_or(Error::Certificate("truncated"))?
            .iter()
            .fold(0, |length, byte| (length << 8) | usize::from(*byte));
        (length, 2 + count)
    };
    let content = start + header;
    let end = content
        .checked_add(length)
        .filter(|end| *end <= bytes.len())
        .ok_or(Error::Certificate("truncated"))?;
    Ok(Der {
        tag,
        start,
        content,
        end,
    })
}

/// The SHA-384 of a certificate's `tbsCertificate`, and its signature `r ‖ s`
/// (`parseCertSignature`).
fn certificate_signature(certificate: &[u8]) -> Result<([u8; 48], [u8; 96]), Error> {
    let root = der(certificate, 0)?;
    if root.tag != 0x30 {
        return Err(Error::Certificate("not a `SEQUENCE`"));
    }
    let tbs = der(certificate, root.content)?;
    let algorithm = der(certificate, tbs.end)?;
    let bits = der(certificate, algorithm.end)?;
    if bits.tag != 0x03 || certificate.get(bits.content) != Some(&0) {
        return Err(Error::Certificate(
            "the signature is not a whole `BIT STRING`",
        ));
    }
    let ecdsa = der(certificate, bits.content + 1)?;
    if ecdsa.tag != 0x30 {
        return Err(Error::Certificate("the signature is not a `SEQUENCE`"));
    }
    let r = der(certificate, ecdsa.content)?;
    let s = der(certificate, r.end)?;
    let mut signature = [0; 96];
    for (half, integer) in signature.chunks_mut(48).zip([r, s]) {
        let value = &certificate[integer.content..integer.end];
        let value = &value[value.iter().take_while(|byte| **byte == 0).count()..];
        if integer.tag != 0x02 || value.len() > 48 {
            return Err(Error::Certificate(
                "a signature component is not a 48-byte `INTEGER`",
            ));
        }
        half[48 - value.len()..].copy_from_slice(value);
    }
    Ok((
        Sha384::digest(&certificate[tbs.start..tbs.end]).into(),
        signature,
    ))
}

#[cfg(test)]
mod tests {
    use super::{Error, Sha384, certificate, der, signature};
    use ciborium::Value;
    use sha2::{Digest as _, Sha256};

    /// A generation document of zkvm-tee's enclave on AWS Nitro, with its certificate chain.
    const GENERATION: &[u8] = include_bytes!("../../nitro/tests/data/nitro-generation.cbor");

    /// A `COSE_Sign1` document's protected header, payload and signature.
    fn cose(document: &[u8]) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        let Value::Array(items) = ciborium::from_reader(document).unwrap() else {
            panic!("a COSE_Sign1 array");
        };
        let bytes = |item: &Value| item.as_bytes().unwrap().clone();
        (bytes(&items[0]), bytes(&items[2]), bytes(&items[3]))
    }

    /// A document payload's CA bundle, the root first, then its certificate.
    fn chain(payload: &[u8]) -> Vec<Vec<u8>> {
        let Value::Map(entries) = ciborium::from_reader(payload).unwrap() else {
            panic!("a payload map");
        };
        let field = |name: &str| {
            entries
                .iter()
                .find(|(key, _)| key.as_text() == Some(name))
                .unwrap()
                .1
                .clone()
        };
        let mut chain: Vec<Vec<u8>> = field("cabundle")
            .as_array()
            .unwrap()
            .iter()
            .map(|certificate| certificate.as_bytes().unwrap().clone())
            .collect();
        chain.push(field("certificate").as_bytes().unwrap().clone());
        chain
    }

    /// The public key (`x ‖ y`) of a certificate's `subjectPublicKeyInfo`.
    fn public_key(certificate: &[u8]) -> Vec<u8> {
        let root = der(certificate, 0).unwrap();
        let tbs = der(certificate, root.content).unwrap();
        let mut field = der(certificate, tbs.content).unwrap();
        if field.tag == 0xa0 {
            field = der(certificate, field.end).unwrap();
        }
        // From the serial number: the signature algorithm, issuer, validity, subject, and key.
        for _ in 0..5 {
            field = der(certificate, field.end).unwrap();
        }
        let algorithm = der(certificate, field.content).unwrap();
        let key = der(certificate, algorithm.end).unwrap();
        certificate[key.end - 96..key.end].to_vec()
    }

    #[test]
    fn hints_are_the_reference_generators() {
        // The number and SHA-256 of the hints that nitro-validator's `tools/p384_hints.js` gives
        // for each certificate below the root, then for the document's signature.
        let expected = [
            (
                573,
                "685f907dc6d90a75cf6f59b8603de9fb00fc5c5e49a36784922c4cd6d5d6d542",
            ),
            (
                571,
                "83e8e6ed717c0c2097abef1a4f61229a348d291eefecdeb033a3d3a62f176531",
            ),
            (
                572,
                "92a7a6bafdad0c0ac3578226b8a4375915cca0d44179bd02d48c97ee6978d76f",
            ),
            (
                568,
                "4451a10a41666cb228dd6636e7755d70f32eb952f0575d0d3280d97736663c5a",
            ),
            (
                572,
                "7fd68ced042bb91fb591a609ab9def2d65bc52600931edc1bdbbb1c7a7d32fc6",
            ),
        ];
        let (protected, payload, signed) = cose(GENERATION);
        let chain = chain(&payload);
        let mut actual: Vec<Vec<u8>> = chain
            .windows(2)
            .map(|pair| certificate(&pair[1], &public_key(&pair[0])).unwrap())
            .collect();
        // What the document signs: its `Sig_structure`.
        let mut signed_structure = Vec::new();
        let structure = Value::Array(vec![
            Value::Text("Signature1".into()),
            Value::Bytes(protected),
            Value::Bytes(Vec::new()),
            Value::Bytes(payload.clone()),
        ]);
        ciborium::into_writer(&structure, &mut signed_structure).unwrap();
        let leaf = public_key(chain.last().unwrap());
        actual.push(signature(&Sha384::digest(&signed_structure), &signed, &leaf).unwrap());
        assert_eq!(actual.len(), expected.len());
        for (hints, (count, sha256)) in actual.iter().zip(expected) {
            assert_eq!(hints.len(), count * 48);
            assert_eq!(hex::encode(Sha256::digest(hints)), sha256);
        }
    }

    #[test]
    fn only_a_signature_that_verifies_has_hints() {
        let (_, payload, _) = cose(GENERATION);
        let chain = chain(&payload);
        let (issuer, leaf) = (&chain[chain.len() - 2], &chain[chain.len() - 1]);
        let key = public_key(issuer);
        assert!(certificate(leaf, &key).is_ok());
        // Another issuer's key, another `s`, a point off the curve, and malformed inputs.
        assert_eq!(
            certificate(leaf, &public_key(&chain[0])),
            Err(Error::Signature)
        );
        let mut changed = leaf.clone();
        *changed.last_mut().unwrap() ^= 1;
        assert_eq!(certificate(&changed, &key), Err(Error::Signature));
        let mut off = key.clone();
        off[95] ^= 1;
        assert_eq!(certificate(leaf, &off), Err(Error::PublicKey));
        assert!(matches!(
            certificate(&leaf[..10], &key),
            Err(Error::Certificate(_))
        ));
        assert_eq!(signature(&[0; 48], &[0; 95], &key), Err(Error::Length));
        assert_eq!(
            signature(&[0; 48], &[0; 96], &key),
            Err(Error::ScalarBounds)
        );
    }
}
