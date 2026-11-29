//! Smoke test of SP1's built coordinator with its `sim` feature, over TCP, executing a real Guest
//! in process. Requires the SP1 test Guest records and the separate simulation build:
//! `cargo build --manifest-path sp1/enclave/Cargo.toml -p zkvm-tee-sp1-nitro-enclave --features sim
//! --target-dir target/sp1-simulation`. `ZKVM_TEE_SP1_SIM_BIN` selects the simulator. The command
//! line's end to end (`cli/tests/e2e`) runs it with confined workers.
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
use zkvm_tee_sp1::{Sp1, verify_receipt};
use zkvm_tee_sp1_testkit::{Guests, leaf, leaf_values};
use zkvm_tee_test_support::simulator::{self, Simulator, binary};
use zkvm_tee_types::Evidence;

// The simulator derives the leaf's verifying key on its first request.
const TIMEOUT: Duration = Duration::from_secs(60);

fn start() -> (Simulator, SocketAddr) {
    let executable = binary(
        "ZKVM_TEE_SP1_SIM_BIN",
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../target/sp1-simulation/debug/zkvm-tee-sp1-nitro-enclave"
        ),
    );
    simulator::start(&executable, TIMEOUT)
}

fn connect(address: SocketAddr) -> Client<Stream<TcpStream>, Sp1> {
    Client::new(Stream::new(
        simulator::connect(address, TIMEOUT),
        DEFAULT_MAX_FRAME,
    ))
}

fn attest_and_verify(client: &mut Client<Stream<TcpStream>, Sp1>, document: &Evidence) {
    let guests = Guests::load();
    let identity = concat!("zkvm-tee-sp1-nitro-enclave/sim/", env!("CARGO_PKG_VERSION"));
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
    let request = leaf(&guests, "leaf", message).flatten().request;
    let attested = client.attest(request).expect("attest real Guest over TCP");
    assert_eq!(attested.public_values, leaf_values(message));
    verify_receipt(
        &attested.receipt,
        attested.program_vkey,
        &attested.public_values,
        &signer,
        &policy,
        platform.now_ms(),
    )
    .expect("verify the signed claim against the admitted key");
    assert!(
        verify_receipt(
            &attested.receipt,
            attested.program_vkey,
            b"other public values",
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
#[ignore = "requires SP1's built simulation binary and test Guest records"]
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
