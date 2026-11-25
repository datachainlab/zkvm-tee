//! Leaf certificates in real NSM documents, taken from a probe enclave on EC2 (us-east-1), for
//! the KMS checks. The NSM makes a leaf when it signs a document and has no valid one: at an
//! enclave's first document rather than at boot, and again once the leaf has expired. The leaf
//! begins three seconds before that document and lasts three hours.
use ciborium::Value;
use x509_cert::{Certificate, der::Decode as _, time::Time};
use zkvm_tee_nitro::document;

/// One enclave, 19 minutes before the leaf of its first documents expired.
const EXPIRING: &[u8] = include_bytes!("data/pcr-probe-expiring.cbor");
const EXPIRING_MS: u64 = 1_793_470_603_495;
/// That leaf's `notAfter`, 18:36:01Z: three hours after the enclave's first document.
const FIRST_LEAF_UNTIL_MS: u64 = 1_793_471_761_000;
/// The same enclave, 2 minutes after the leaf expired.
const RENEWED: &[u8] = include_bytes!("data/pcr-probe-renewed.cbor");
const RENEWED_MS: u64 = 1_793_471_895_338;
/// Its leaf, from 18:38:12Z to 21:38:15Z.
const RENEWED_LEAF_MS: (u64, u64) = (1_793_471_892_000, 1_793_482_695_000);
/// The first document of another enclave, 85 seconds after it started.
const DELAYED: &[u8] = include_bytes!("data/pcr-probe-delayed.cbor");
const DELAYED_MS: u64 = 1_793_472_197_505;
/// When `nitro-cli` logged that enclave's ID (`/var/log/nitro_enclaves`), 18:41:51.998Z.
const DELAYED_STARTED_MS: u64 = 1_793_472_111_998;
/// Its leaf, from 18:43:14Z to 21:43:17Z.
const DELAYED_LEAF_MS: (u64, u64) = (1_793_472_194_000, 1_793_482_997_000);

/// The validity of a document's leaf certificate (Unix milliseconds), read without verifying.
fn leaf_validity(bytes: &[u8]) -> (u64, u64) {
    let Ok(Value::Array(cose)) = ciborium::from_reader(bytes) else {
        unreachable!()
    };
    let Value::Bytes(payload) = &cose[2] else {
        unreachable!()
    };
    let Ok(Value::Map(entries)) = ciborium::from_reader(payload.as_slice()) else {
        unreachable!()
    };
    let Some((_, Value::Bytes(leaf))) = entries
        .iter()
        .find(|(key, _)| *key == Value::Text("certificate".into()))
    else {
        unreachable!()
    };
    let validity = Certificate::from_der(leaf)
        .unwrap()
        .tbs_certificate
        .validity;
    let ms = |time: Time| u64::try_from(time.to_unix_duration().as_millis()).unwrap();
    (ms(validity.not_before), ms(validity.not_after))
}

#[test]
fn an_expired_leaf_is_replaced_at_the_next_document() {
    let expiring = document::verify(EXPIRING).unwrap();
    let renewed = document::verify(RENEWED).unwrap();
    assert_eq!(
        (
            expiring.document.timestamp_ms,
            renewed.document.timestamp_ms
        ),
        (EXPIRING_MS, RENEWED_MS)
    );
    assert_eq!(expiring.document.module_id, renewed.document.module_id);
    assert_eq!(expiring.not_after_ms, FIRST_LEAF_UNTIL_MS);
    assert!(FIRST_LEAF_UNTIL_MS < RENEWED_LEAF_MS.0);
    assert_eq!(leaf_validity(RENEWED), RENEWED_LEAF_MS);
    assert_eq!(renewed.not_after_ms, RENEWED_LEAF_MS.1);
}

#[test]
fn the_first_leaf_begins_at_the_first_document_not_at_boot() {
    let delayed = document::verify(DELAYED).unwrap();
    assert_eq!(delayed.document.timestamp_ms, DELAYED_MS);
    assert_eq!(leaf_validity(DELAYED), DELAYED_LEAF_MS);
    assert_eq!(delayed.not_after_ms, DELAYED_LEAF_MS.1);
    assert!(DELAYED_STARTED_MS < DELAYED_LEAF_MS.0);
    assert!(DELAYED_LEAF_MS.0 < DELAYED_MS);
}
