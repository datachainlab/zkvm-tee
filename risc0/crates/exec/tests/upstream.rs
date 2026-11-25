//! zkvm-tee's RISC Zero values against the pinned release's crates: the `ok` claim digests of the
//! fixed vectors, the selector of the release's Groth16 verifier, and the digest type.
use risc0_zkvm::{
    Groth16ReceiptVerifierParameters, MaybePruned, ReceiptClaim,
    sha::{self, Digestible},
};
use serde_json::Value;
use std::collections::BTreeSet;
use zkvm_tee_risc0::{journal_digest, ok_claim_digest, onchain::GROTH16_SELECTOR};
use zkvm_tee_risc0_exec::{from_risc0, to_risc0};
use zkvm_tee_types::Digest;

const VECTORS: &str = include_str!("../../../../contracts/test/fixtures/risc0-ok-claims.json");

fn bytes(value: &Value) -> Vec<u8> {
    let hex = value.as_str().unwrap().strip_prefix("0x").unwrap();
    hex::decode(hex).unwrap()
}

fn digest(value: &Value) -> Digest {
    Digest::from(<[u8; 32]>::try_from(bytes(value)).unwrap())
}

#[test]
fn the_fixed_vectors_are_this_releases_ok_claims() {
    let vectors: Value = serde_json::from_str(VECTORS).unwrap();
    for (name, vector) in vectors["vectors"].as_object().unwrap() {
        let (image, journal) = (
            to_risc0(digest(&vector["imageId"])),
            bytes(&vector["journal"]),
        );
        let expected = to_risc0(digest(&vector["claimDigest"]));
        // The journal itself, and pruned to its digest.
        assert_eq!(
            ReceiptClaim::ok(image, journal.clone()).digest(),
            expected,
            "{name}"
        );
        let pruned = MaybePruned::<Vec<u8>>::Pruned(to_risc0(digest(&vector["journalDigest"])));
        assert_eq!(ReceiptClaim::ok(image, pruned).digest(), expected, "{name}");
        // zkvm-tee's computation, which the host uses.
        let ours = ok_claim_digest(from_risc0(image), journal_digest(&journal));
        assert_eq!(to_risc0(ours), expected, "{name}");
    }
}

#[test]
fn the_groth16_selector_is_this_releases() {
    let parameters = Groth16ReceiptVerifierParameters::default().digest();
    assert_eq!(GROTH16_SELECTOR, parameters.as_bytes()[..4]);
}

#[test]
fn conversions_keep_the_bytes() {
    let bytes: [u8; 32] = core::array::from_fn(|i| u8::try_from(i * 9 % 256).unwrap());
    let ours = Digest::from(bytes);
    let theirs = sha::Digest::from(bytes);
    assert_eq!(to_risc0(ours), theirs);
    assert_eq!(from_risc0(theirs), ours);
    assert_eq!(ours.to_words(), <[u32; 8]>::from(theirs));
    assert_eq!(ours.to_string(), theirs.to_string());
    assert_eq!(format!("{ours:?}"), format!("{theirs:?}"));
}

#[test]
fn digests_encode_and_order_as_risc0_digests() {
    // Bytes whose 32-bit words are large, small, equal in some positions and not in others.
    let digests: Vec<[u8; 32]> = (0_u32..64)
        .map(|seed| {
            core::array::from_fn(|i| {
                let i = u32::try_from(i).unwrap();
                let byte = (seed * 37 + i * (seed % 7 + 1) * 11) % 256;
                if seed % 5 == 0 && i % 4 == 0 {
                    0
                } else {
                    u8::try_from(byte).unwrap()
                }
            })
        })
        .collect();
    for bytes in &digests {
        let (ours, theirs) = (Digest::from(*bytes), sha::Digest::from(*bytes));
        assert_eq!(
            postcard::to_allocvec(&ours).unwrap(),
            postcard::to_allocvec(&theirs).unwrap()
        );
        assert_eq!(
            serde_json::to_string(&ours).unwrap(),
            serde_json::to_string(&theirs).unwrap()
        );
        assert_eq!(from_risc0(theirs), ours);
    }
    let ours: Vec<Digest> = digests
        .iter()
        .map(|bytes| Digest::from(*bytes))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let theirs: Vec<Digest> = digests
        .iter()
        .map(|bytes| sha::Digest::from(*bytes))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(from_risc0)
        .collect();
    assert_eq!(ours, theirs);
}
