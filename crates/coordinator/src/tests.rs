use crate::answer_boot;
use std::{
    net::{TcpListener, TcpStream},
    thread,
    time::Duration,
};
use zkvm_tee_attest::KeyError;
use zkvm_tee_enclave::{BootError, await_init, server::Config};
use zkvm_tee_protocol::{
    Attest, DEFAULT_MAX_FRAME, ErrorCode, PROTOCOL_VERSION, PeerClaim, Request, Response, Zkvm,
    read_frame, write_frame,
};
use zkvm_tee_types::{Evidence, PlatformKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct BootOnly;

impl Zkvm for BootOnly {
    type Attest = Self;
    type Attested = ();
}

impl Attest for BootOnly {
    fn peers(&self) -> &[PeerClaim] {
        &[]
    }

    fn claim_document(&self) -> bool {
        false
    }
}

fn exchange(
    booted: Result<(u8, Evidence), BootError>,
    sealed: Option<(String, Vec<u8>, Vec<u8>)>,
) -> (Response<BootOnly>, anyhow::Result<u8>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
        let pending = await_init::<BootOnly, _>(&listener, Config::default()).unwrap();
        answer_boot(pending, booted, sealed)
    });
    let mut client = TcpStream::connect(address).unwrap();
    let timeout = Some(Duration::from_secs(5));
    client.set_read_timeout(timeout).unwrap();
    client.set_write_timeout(timeout).unwrap();
    write_frame(
        &mut client,
        &Request::<BootOnly>::Init {
            protocol: PROTOCOL_VERSION,
            sealing: None,
        },
        DEFAULT_MAX_FRAME,
    )
    .unwrap();
    let response = read_frame(&mut client, DEFAULT_MAX_FRAME).unwrap().unwrap();
    (response, server.join().unwrap())
}

#[test]
fn boot_success_sends_the_sealed_key_and_returns_the_runtime() {
    let document = Evidence {
        kind: PlatformKind::Nitro,
        document: vec![3, 4],
    };
    let key_arn = "arn:aws:kms:us-east-1:123456789012:key/1234abcd";
    let (response, runtime) = exchange(
        Ok((7, document.clone())),
        Some((key_arn.to_owned(), vec![1], vec![2])),
    );
    assert_eq!(runtime.unwrap(), 7);
    let Response::Booted(booted) = response else {
        panic!("unexpected response: {response:?}");
    };
    assert_eq!(booted.document, document);
    let sealed = booted.sealed.unwrap();
    assert_eq!(sealed.key_arn, key_arn);
    assert_eq!(sealed.data_key, vec![1]);
    assert_eq!(sealed.key, vec![2]);
    assert_eq!(sealed.document, document);
}

#[test]
fn boot_failure_is_sent_before_returning_the_original_error() {
    let error = BootError::Key(KeyError("sealed key unavailable".into()));
    let message = error.to_string();
    let (response, returned) = exchange(Err(error), None);
    let Response::Error(report) = response else {
        panic!("unexpected response: {response:?}");
    };
    assert_eq!(report.code, ErrorCode::Platform);
    assert_eq!(report.node, None);
    assert_eq!(report.message, message);
    assert!(matches!(
        returned.unwrap_err().downcast_ref::<BootError>(),
        Some(BootError::Key(KeyError(message))) if message == "sealed key unavailable"
    ));
}
