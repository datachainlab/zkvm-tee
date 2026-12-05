//! Boot, identity, admission control and the frame server, over TCP, with the test engine of
//! `toy`. A zkVM's own runtime tests are in its directory (for RISC Zero,
//! `risc0/crates/exec/tests`).
mod toy;

use std::{
    io::Write,
    net::{SocketAddr, TcpListener, TcpStream},
    sync::Arc,
    thread,
};
use toy::{Request, Response, Toy, ToyEngine, claim, request};
use zkvm_tee_attest::{AdmissionError, Ephemeral, Platform, Policy, Verifiers, verify_receipt};
use zkvm_tee_enclave::server::Config as ServerConfig;
use zkvm_tee_enclave::{Config, Enclave, await_init, serve};
use zkvm_tee_host::{Client, ClientError, Stream};
use zkvm_tee_nitro::{
    NitroVerifier,
    sim::{Clock, SimulatedNsm},
};
use zkvm_tee_protocol::{Booted, ErrorCode, PROTOCOL_VERSION, read_frame, write_frame};
use zkvm_tee_types::Evidence;

type TestEnclave = Enclave<Arc<SimulatedNsm>, ToyEngine>;
type TestClient = Client<Stream<TcpStream>, Toy>;

fn platform() -> Arc<SimulatedNsm> {
    Arc::new(SimulatedNsm::new(
        SimulatedNsm::pcrs("runtime test"),
        Clock::System,
    ))
}

fn boot(platform: &Arc<SimulatedNsm>, config: Config) -> (TestEnclave, Evidence) {
    Enclave::boot(
        Arc::clone(platform),
        Verifiers::default().with(NitroVerifier::simulated()),
        ToyEngine::default(),
        &mut Ephemeral,
        config,
    )
    .expect("boot")
}

fn policy(platform: &SimulatedNsm) -> Policy {
    Policy {
        measurements: [platform.measurement().unwrap().digest()].into(),
        max_age_ms: 60_000,
        accept_kms_sealed_keys: false,
    }
}

fn verifiers() -> Verifiers {
    Verifiers::default().with(NitroVerifier::simulated())
}

/// Serve `enclave` on an ephemeral local port.
fn listen(enclave: TestEnclave) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let enclave = Arc::new(enclave);
    thread::spawn(move || {
        serve(
            &enclave,
            &listener,
            ServerConfig {
                max_connections: 4,
                ..ServerConfig::default()
            },
        )
    });
    address
}

#[test]
fn key_generation_requires_matching_init_protocol() {
    let platform = platform();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let booting = Arc::clone(&platform);
    thread::spawn(move || {
        let server = ServerConfig {
            max_connections: 4,
            ..ServerConfig::default()
        };
        let pending = await_init::<Toy, _>(&listener, server).unwrap();
        let (enclave, document) = Enclave::boot(
            booting,
            verifiers(),
            ToyEngine::default(),
            &mut Ephemeral,
            Config::default(),
        )
        .unwrap();
        pending
            .answer(Ok(Booted {
                document,
                sealed: None,
            }))
            .unwrap();
        serve(&Arc::new(enclave), &listener, server)
    });
    // Before Init the enclave has no key: every other request is refused.
    let mut early = TestClient::connect(address).unwrap();
    assert!(matches!(
        early.status(),
        Err(ClientError::Enclave(report)) if report.message.contains("waiting for Init")
    ));
    drop(early);
    // An Init of another protocol is refused before the enclave has a key.
    let mut stream = TcpStream::connect(address).unwrap();
    let other = Request::Init {
        protocol: PROTOCOL_VERSION + 1,
        sealing: None,
    };
    write_frame(&mut stream, &other, u32::MAX).unwrap();
    match read_frame::<_, Response>(&mut stream, u32::MAX).unwrap() {
        Some(Response::Error(report)) => {
            assert_eq!(report.code, ErrorCode::Protocol);
            assert!(report.message.contains("not supported"), "{report:?}");
        }
        other => panic!("expected a protocol error, got {other:?}"),
    }
    drop(stream);
    let mut client = TestClient::connect(address).unwrap();
    let document = client.init().unwrap();
    policy(&platform)
        .admit(&verifiers(), &document, platform.now_ms())
        .unwrap();
    // Init's connection closes after its answer; ordinary requests use a new connection.
    let mut again = TestClient::connect(address).unwrap();
    assert_eq!(again.status().unwrap().protocol, PROTOCOL_VERSION);
    // Once running, it refuses another Init.
    assert!(matches!(
        again.init(),
        Err(ClientError::Enclave(report)) if report.message.contains("already running")
    ));
}

#[test]
fn key_lifetime_starts_at_document_issuance() {
    let platform = Arc::new(SimulatedNsm::new(
        SimulatedNsm::pcrs("runtime test"),
        Clock::manual(1_000_000),
    ));
    let (_, document) = boot(&platform, Config::default());
    let policy = policy(&platform);
    let generated = policy.admit(&verifiers(), &document, 1_000_000).unwrap();
    assert_eq!(generated.issued_at_ms, 1_000_000);
    // The original document starts the key lifetime at generation.
    platform.advance(policy.max_age_ms);
    assert_eq!(
        policy.admit(&verifiers(), &document, platform.now_ms()),
        Err(AdmissionError::Expired {
            expires_at_ms: 1_000_000 + policy.max_age_ms,
            now_ms: platform.now_ms()
        })
    );
}

#[test]
fn malformed_frames_are_answered_then_the_connection_closes() {
    let platform = platform();
    let address = listen(boot(&platform, Config::default()).0);

    let mut stream = TcpStream::connect(address).unwrap();
    stream.write_all(&[0, 0, 0, 2, 0xff, 0xff]).unwrap();
    match read_frame::<_, Response>(&mut stream, u32::MAX).unwrap() {
        Some(Response::Error(report)) => assert_eq!(report.code, ErrorCode::Protocol),
        other => panic!("expected a protocol error, got {other:?}"),
    }
    assert!(matches!(
        read_frame::<_, Response>(&mut stream, u32::MAX),
        Ok(None)
    ));

    // The length is refused before the payload is read.
    let mut stream = TcpStream::connect(address).unwrap();
    stream.write_all(&u32::MAX.to_be_bytes()).unwrap();
    match read_frame::<_, Response>(&mut stream, u32::MAX).unwrap() {
        Some(Response::Error(report)) => {
            assert_eq!(report.code, ErrorCode::Protocol);
            assert!(report.message.contains("exceeds"), "{report:?}");
        }
        other => panic!("expected a protocol error, got {other:?}"),
    }

    let mut stream = TcpStream::connect(address).unwrap();
    write_frame(&mut stream, &Request::Status { protocol: 99 }, u32::MAX).unwrap();
    match read_frame::<_, Response>(&mut stream, u32::MAX).unwrap() {
        Some(Response::Error(report)) => assert_eq!(report.code, ErrorCode::Protocol),
        other => panic!("expected a protocol error, got {other:?}"),
    }
}

#[test]
fn requests_beyond_capacity_are_refused_as_busy() {
    let platform = platform();
    let (enclave, _) = boot(&platform, Config { max_concurrent: 0 });
    // A valid request: it is refused for want of a slot, not for its form.
    let report = enclave
        .attest(&request(b"x", Vec::new(), false))
        .unwrap_err();
    assert_eq!(report.code, ErrorCode::Busy);
    assert_eq!(enclave.status().busy, 1);
}

#[test]
fn engine_panic_fails_only_the_current_request() {
    let platform = platform();
    // An engine that panics, as executor bugs reachable from a Guest do.
    let (enclave, _) = Enclave::boot(
        Arc::clone(&platform),
        verifiers(),
        ToyEngine {
            panics: true,
            ..ToyEngine::default()
        },
        &mut Ephemeral,
        Config::default(),
    )
    .unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    thread::spawn(move || {
        serve(
            &Arc::new(enclave),
            &listener,
            ServerConfig {
                max_connections: 1,
                ..ServerConfig::default()
            },
        )
    });
    let mut client = TestClient::connect(address).unwrap();
    match client.attest(request(b"x", Vec::new(), false)) {
        Err(ClientError::Enclave(report)) => assert_eq!(report.code, ErrorCode::Internal),
        other => panic!("expected an internal error, got {other:?}"),
    }
    // The connection, the slot and the counters survive.
    let status = client.status().unwrap();
    assert_eq!((status.in_flight, status.failed), (0, 1));
}

#[test]
fn tcp_receipt_verifies_for_admitted_signer_and_expected_claim() {
    let platform = platform();
    let (enclave, document) = boot(&platform, Config::default());
    let policy = policy(&platform);
    let signer = policy
        .admit(&verifiers(), &document, platform.now_ms())
        .unwrap();
    assert_eq!(signer.address, enclave.signer());
    let mut client = TestClient::connect(listen(enclave)).unwrap();
    let attested = client.attest(request(b"tcp", Vec::new(), false)).unwrap();
    verify_receipt(
        &attested.receipt,
        claim(b"tcp", &[]),
        &signer,
        &policy,
        platform.now_ms(),
    )
    .unwrap();
    assert!(
        verify_receipt(
            &attested.receipt,
            claim(b"another input", &[]),
            &signer,
            &policy,
            platform.now_ms()
        )
        .is_err()
    );
    assert_eq!(client.status().unwrap().attested, 1);
}
