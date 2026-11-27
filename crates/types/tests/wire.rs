//! Wire fixtures, which need none of the optional cryptographic operations (`crypto`).
use zkvm_tee_types::{
    Digest, Evidence, Measurement, PeerTimes, PlatformKind, SIGNATURE_LEN, SignatureScheme,
    TeeReceipt,
};

#[test]
fn receipt_wire_keeps_the_scheme_claim_peer_times_and_signature() {
    let receipt = TeeReceipt {
        scheme: SignatureScheme::Secp256k1Keccak,
        claim_digest: Digest::from_words([1, 2, 3, 4, 5, 6, 7, 8]),
        peers: PeerTimes {
            oldest_evidence_ms: 128,
        },
        signature: [0x42; SIGNATURE_LEN],
    };
    // Scheme 0, eight digest words, an unsigned varint, then a 65-byte string.
    // This fixture checks the encoding, not the validity of the signature's contents.
    let mut wire = vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 0x80, 1, 65];
    wire.extend_from_slice(&[0x42; SIGNATURE_LEN]);
    assert_eq!(postcard::to_allocvec(&receipt).unwrap(), wire);
    assert_eq!(postcard::from_bytes::<TeeReceipt>(&wire).unwrap(), receipt);
}

#[test]
fn evidence_and_measurement_wire_keep_their_tags_and_lengths() {
    let evidence = Evidence {
        kind: PlatformKind::Nitro,
        document: vec![0xaa, 0xbb],
    };
    let wire = [0, 2, 0xaa, 0xbb];
    assert_eq!(postcard::to_allocvec(&evidence).unwrap(), wire);
    assert_eq!(postcard::from_bytes::<Evidence>(&wire).unwrap(), evidence);

    let measurement = Measurement::Nitro {
        pcr0: [1; 48],
        pcr1: [2; 48],
        pcr2: [3; 48],
    };
    let mut wire = vec![0];
    for byte in [1, 2, 3] {
        wire.push(48);
        wire.extend_from_slice(&[byte; 48]);
    }
    assert_eq!(postcard::to_allocvec(&measurement).unwrap(), wire);
    assert_eq!(
        postcard::from_bytes::<Measurement>(&wire).unwrap(),
        measurement
    );
}
