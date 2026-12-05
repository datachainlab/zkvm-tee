//! The `ok` claim digests of the fixed vectors. The RISC Zero workspace's tests check the pinned
//! release's `ReceiptClaim::ok` against them, and the contract tests check Solidity's
//! `ReceiptClaimLib.ok`.
use serde_json::Value;
use zkvm_tee_risc0::{journal_digest, ok_claim_digest};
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
fn ok_claim_digests_are_those_of_the_fixed_vectors() {
    let vectors: Value = serde_json::from_str(VECTORS).unwrap();
    let vectors = vectors["vectors"].as_object().unwrap();
    let journals: Vec<Vec<u8>> = vectors.values().map(|v| bytes(&v["journal"])).collect();
    assert!(journals.iter().any(Vec::is_empty) && journals.iter().any(|j| !j.is_empty()));
    for (name, vector) in vectors {
        let journal = journal_digest(&bytes(&vector["journal"]));
        assert_eq!(journal, digest(&vector["journalDigest"]), "{name}");
        assert_eq!(
            ok_claim_digest(digest(&vector["imageId"]), journal),
            digest(&vector["claimDigest"]),
            "{name}"
        );
    }
}
