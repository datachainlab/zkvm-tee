//! Smoke test of the built coordinator's `sim` feature over TCP, executing a real Guest in
//! process. Requires test Guest records and the separate simulation build. `ZKVM_TEE_RISC0_SIM_BIN`
//! selects the simulator. The command line's end to end (`cli/tests/e2e`) runs it with confined
//! workers.
use std::{
    net::{SocketAddr, TcpStream},
    time::Duration,
};
use zkvm_tee_attest::{Platform, Policy, Verifiers};
use zkvm_tee_host::{Client, ClientError, Stream};
use zkvm_tee_nitro::{
    NitroVerifier, SimulatedNitroVerifier,
    sim::{Clock, SimulatedNsm},
};
use zkvm_tee_protocol::{DEFAULT_MAX_FRAME, ErrorCode, PROTOCOL_VERSION};
use zkvm_tee_risc0::{Risc0, verify_receipt};
use zkvm_tee_risc0_testkit::{Guests, leaf, leaf_target};
use zkvm_tee_test_support::simulator::{self, Simulator, binary};
use zkvm_tee_types::Evidence;

const TIMEOUT: Duration = Duration::from_secs(20);

fn start() -> (Simulator, SocketAddr) {
    let executable = binary(
        "ZKVM_TEE_RISC0_SIM_BIN",
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../target/risc0-simulation/debug/zkvm-tee-risc0-nitro-enclave"
        ),
    );
    simulator::start(&executable, TIMEOUT)
}

fn connect(address: SocketAddr) -> Client<Stream<TcpStream>, Risc0> {
    Client::new(Stream::new(
        simulator::connect(address, TIMEOUT),
        DEFAULT_MAX_FRAME,
    ))
}

fn attest_and_verify(client: &mut Client<Stream<TcpStream>, Risc0>, document: &Evidence) {
    let guests = Guests::load();
    let identity = concat!(
        "zkvm-tee-risc0-nitro-enclave/sim/",
        env!("CARGO_PKG_VERSION")
    );
    let platform = SimulatedNsm::new(SimulatedNsm::pcrs(identity), Clock::System);
    let measurement = platform.measurement().unwrap();
    let policy = Policy {
        measurements: [measurement.digest()].into(),
        max_age_ms: 60_000,
        accept_kms_sealed_keys: false,
    };
    assert_eq!(client.status().unwrap().protocol, PROTOCOL_VERSION);
    // The generation document, which the host kept, admits the key: the enclave's measurement.
    let signer = policy
        .admit(
            &Verifiers::default().with(SimulatedNitroVerifier),
            document,
            platform.now_ms(),
        )
        .expect("admit simulation key under the explicit simulation root");
    assert_eq!(signer.measurement, measurement.digest());
    assert!(
        policy
            .admit(
                &Verifiers::default().with(NitroVerifier),
                document,
                platform.now_ms(),
            )
            .is_err(),
        "simulation evidence must not verify under the AWS root"
    );

    let message = b"simulation binary";
    let journal = leaf_target(&[1; 32], message);
    let request = leaf(&guests, "leaf", 1, message).flatten().request;
    let attested = client.attest(request).expect("attest real Guest over TCP");
    assert_eq!(attested.image_id, guests.leaf.image_id);
    assert_eq!(attested.journal, journal);
    verify_receipt(
        &attested.receipt,
        guests.leaf.image_id,
        &journal,
        &signer,
        &policy,
        platform.now_ms(),
    )
    .expect("verify the signed claim against the admitted key");
    assert!(
        verify_receipt(
            &attested.receipt,
            guests.leaf.image_id,
            b"another journal",
            &signer,
            &policy,
            platform.now_ms(),
        )
        .is_err()
    );
    let status = client.status().unwrap();
    assert_eq!(
        (status.attested, status.failed, status.in_flight),
        (1, 0, 0)
    );
}

#[test]
#[ignore = "requires the built simulation binary and test Guest records"]
fn simulation_binary_waits_for_init_and_signs_an_in_process_execution() {
    let (_simulator, address) = start();
    let mut pending = connect(address);
    assert!(matches!(
        pending.status(),
        Err(ClientError::Enclave(report)) if report.code == ErrorCode::Protocol
            && report.message.contains("waits for Init")
    ));
    let document = pending.init().expect("initialize simulation binary");
    drop(pending);
    // Init's connection closes after its answer; ordinary requests use a new connection.
    let mut client = connect(address);
    attest_and_verify(&mut client, &document);
    assert!(matches!(
        client.init(),
        Err(ClientError::Enclave(report)) if report.code == ErrorCode::Protocol
            && report.message.contains("runs already")
    ));
}
