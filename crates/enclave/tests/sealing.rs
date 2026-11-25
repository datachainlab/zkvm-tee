//! Sealed keys at boot, on the simulated platform: a restored key boots with the generation
//! document stored with it, and only with one of its own; the host signs a sealing provider's
//! KMS requests on the `Init` connection. KMS itself is exercised on EC2 (`zkvm-tee-kms`).
mod toy;

use k256::ecdsa::SigningKey;
use std::{
    net::{TcpListener, TcpStream},
    sync::Arc,
    thread,
};
use toy::{Toy, ToyEngine};
use zkvm_tee_attest::{
    AdmissionError, Ephemeral, KeyError, KeyProvider, Platform, ProvidedKey, Verifiers,
};
use zkvm_tee_enclave::server::Config as ServerConfig;
use zkvm_tee_enclave::{BootError, Config, Enclave, PendingInit, await_init};
use zkvm_tee_host::{Client, ClientError, Stream};
use zkvm_tee_nitro::{
    SimulatedNitroVerifier,
    sim::{Clock, SimulatedNsm},
};
use zkvm_tee_protocol::{Booted, KmsRequest, Sealing};
use zkvm_tee_types::Evidence;

type TestEnclave = Enclave<Arc<SimulatedNsm>, ToyEngine>;

fn platform(label: &str) -> Arc<SimulatedNsm> {
    Arc::new(SimulatedNsm::new(
        SimulatedNsm::pcrs(label),
        Clock::manual(1_800_000_000_000),
    ))
}

fn boot(
    platform: &Arc<SimulatedNsm>,
    keys: &mut dyn KeyProvider,
) -> Result<(TestEnclave, Evidence), BootError> {
    Enclave::boot(
        Arc::clone(platform),
        Verifiers::default().with(SimulatedNitroVerifier),
        ToyEngine::default(),
        keys,
        Config::default(),
    )
}

/// A key as a sealing provider gives it.
struct Given(Option<ProvidedKey>);

impl Given {
    fn generated(key: SigningKey) -> Self {
        Self(Some(ProvidedKey::Generated(key)))
    }

    fn restored(key: SigningKey, document: Evidence) -> Self {
        Self(Some(ProvidedKey::Restored { key, document }))
    }
}

impl KeyProvider for Given {
    fn signing_key(&mut self, _: &dyn Platform) -> Result<ProvidedKey, KeyError> {
        self.0.take().ok_or_else(|| KeyError("given once".into()))
    }
}

fn key(byte: u8) -> SigningKey {
    SigningKey::from_slice(&[byte; 32]).unwrap()
}

#[test]
fn a_restored_key_boots_with_its_own_generation_document_only() {
    let first = platform("sealing test");
    let (generated, document) = boot(&first, &mut Given::generated(key(1))).unwrap();

    // A later enclave of the same image keeps the original document, not a fresh timestamp.
    let later = platform("sealing test");
    later.advance(1_000);
    let (restored, restored_document) =
        boot(&later, &mut Given::restored(key(1), document.clone())).unwrap();
    assert_eq!(restored.signer(), generated.signer());
    assert_eq!(restored_document, document);

    let refused = |platform: &Arc<SimulatedNsm>, key: SigningKey| {
        boot(platform, &mut Given::restored(key, document.clone()))
            .err()
            .expect("booted")
    };
    // A document of another key, which the refusal says, and one of another image.
    let other_key = refused(&platform("sealing test"), key(2));
    assert!(matches!(other_key, BootError::OtherKey), "{other_key}");
    assert!(other_key.to_string().ends_with("is of another key"));
    assert!(matches!(
        refused(&platform("another image"), key(1)),
        BootError::Generation(AdmissionError::Measurement(_))
    ));
}

/// Generates a key after the host signs a request, as `zkvm_tee_kms::KmsKeys` does.
struct Signing<'a>(&'a mut PendingInit<TcpStream, Toy>);

impl KeyProvider for Signing<'_> {
    fn signing_key(&mut self, platform: &dyn Platform) -> Result<ProvidedKey, KeyError> {
        let headers = self
            .0
            .sign(KmsRequest {
                operation: "DescribeKey".into(),
                region: "us-east-1".into(),
                body: b"{}".to_vec(),
            })
            .map_err(KeyError)?;
        assert_eq!(headers, [("authorization".to_owned(), "signed".to_owned())]);
        Ephemeral::generate(platform).map(ProvidedKey::Generated)
    }
}

fn sealing() -> Sealing {
    Sealing {
        key_arn: "arn:aws:kms:us-east-1:123456789012:key/1234abcd".into(),
        proxy_port: 8000,
        sealed: None,
    }
}

/// A test server that exercises the KMS relay during boot. The coordinator tests sealed replies.
fn signing_enclave() -> std::net::SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    thread::spawn(move || {
        let platform = platform("sealing test");
        let mut pending = await_init::<Toy, _>(&listener, ServerConfig::default()).unwrap();
        assert_eq!(pending.sealing.take(), Some(sealing()));
        match boot(&platform, &mut Signing(&mut pending)) {
            Ok((_, document)) => pending
                .answer(Ok(Booted {
                    document,
                    sealed: None,
                }))
                .unwrap(),
            Err(error) => pending.refuse(&error.to_string()).unwrap(),
        }
    });
    address
}

#[test]
fn the_host_signs_kms_requests_on_the_init_connection() {
    let mut client = Client::<Stream<TcpStream>, Toy>::connect(signing_enclave()).unwrap();
    client
        .init_sealed(Some(sealing()), &mut |request| {
            assert_eq!(
                (request.operation.as_str(), request.region.as_str()),
                ("DescribeKey", "us-east-1")
            );
            Ok(vec![("authorization".to_owned(), "signed".to_owned())])
        })
        .unwrap();
    // A host that does not sign gets no enclave.
    let mut client = Client::<Stream<TcpStream>, Toy>::connect(signing_enclave()).unwrap();
    assert!(matches!(
        client.init_sealed(Some(sealing()), &mut |_| Err("no credentials".into())),
        Err(ClientError::Enclave(report)) if report.message.contains("did not sign")
    ));
}
