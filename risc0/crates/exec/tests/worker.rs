//! The worker backend on the test Guests. Requires the Guest build records (see
//! `zkvm-tee-risc0-testkit`) and the separately built `zkvm-tee-risc0-worker-bin` package:
//! `cargo test --manifest-path risc0/Cargo.toml -p zkvm-tee-risc0-exec --features execute --test worker --
//! --include-ignored`.
//! `ZKVM_TEE_RISC0_WORKER_BIN` selects the worker binary, including a wrapper that traces it;
//! otherwise the enclave workspace's target is used.
use std::{path::PathBuf, time::Duration};
use zkvm_tee_risc0::Execution;
use zkvm_tee_risc0_core::{Engine, ExecError, Limits, Resolved};
use zkvm_tee_risc0_exec::{Backend, InProcess, ReleaseAdapter};
use zkvm_tee_risc0_testkit::{Guests, Probe, context_journal, leaf, nested, probe};
use zkvm_tee_worker::Worker;

fn binary() -> PathBuf {
    let binary = std::env::var_os("ZKVM_TEE_RISC0_WORKER_BIN").map_or_else(
        || {
            let profile = if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            };
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../enclave/target")
                .join(profile)
                .join("zkvm-tee-risc0-worker")
        },
        PathBuf::from,
    );
    assert!(
        binary.is_file(),
        "worker binary not found at {}; build zkvm-tee-risc0-worker-bin with \
         --manifest-path risc0/enclave/Cargo.toml, or set ZKVM_TEE_RISC0_WORKER_BIN to its path",
        binary.display()
    );
    binary
}

fn resolve<B: Backend>(backend: B, execution: &Execution) -> Result<Resolved, ExecError> {
    let engine = Engine::new(ReleaseAdapter(backend), Limits::default());
    let flat = execution.flatten();
    let validated = engine.validate(&flat.request).expect("valid request");
    engine.resolve(&validated, &[])
}

fn execution_error(result: Result<Resolved, ExecError>) -> String {
    match result {
        Err(ExecError::Execution { error, .. }) => error.0,
        other => panic!("expected an execution error, got {other:?}"),
    }
}

fn limited(cpu_seconds: u64, timeout: Duration) -> Worker {
    Worker::with_limits(binary(), cpu_seconds, timeout)
}

#[test]
#[ignore = "requires the test Guest build records"]
fn a_worker_observes_what_the_executor_does_in_process() {
    let guests = Guests::load();
    let mut context = probe(&guests, "context", &Probe::Context("K".into()));
    context.args = vec!["a".into(), "bc".into()];
    context.env = vec![("K".into(), "v".into())];
    for execution in [
        leaf(&guests, "leaf", 1, b"m"),
        nested(&guests).0,
        probe(&guests, "keccak", &Probe::Keccak(vec![7; 300])),
        context,
        probe(&guests, "output", &Probe::Output(b"out".to_vec())),
    ] {
        let expected = resolve(InProcess, &execution).unwrap();
        let actual = resolve(Worker::new(binary()), &execution).unwrap();
        assert_eq!(
            (actual.claim_digest, actual.image_id, &actual.journal),
            (expected.claim_digest, expected.image_id, &expected.journal)
        );
        for (actual, expected) in actual.nodes.iter().zip(&expected.nodes) {
            assert_eq!(
                (
                    actual.claim_digest,
                    actual.assumptions_recorded,
                    actual.assumptions_closed,
                    &actual.stdout,
                    &actual.stderr,
                ),
                (
                    expected.claim_digest,
                    expected.assumptions_recorded,
                    expected.assumptions_closed,
                    &expected.stdout,
                    &expected.stderr,
                )
            );
        }
    }
}

#[test]
#[ignore = "requires the test Guest build records"]
fn a_guest_sees_only_the_variables_of_its_request() {
    let guests = Guests::load();
    // Set for this process, which starts the worker, but not in the request.
    assert!(std::env::var_os("PATH").is_some());
    let execution = probe(&guests, "path", &Probe::Context("PATH".into()));
    assert_eq!(
        resolve(Worker::new(binary()), &execution).unwrap().journal,
        context_journal(&[], None)
    );
}

#[test]
#[ignore = "requires the test Guest build records"]
fn a_worker_past_its_deadline_is_killed() {
    let guests = Guests::load();
    let worker = limited(300, Duration::from_secs(2));
    let error = execution_error(resolve(worker, &probe(&guests, "spin", &Probe::Spin)));
    assert!(error.contains("deadline"), "{error}");
}

#[test]
#[ignore = "requires the test Guest build records"]
fn a_worker_past_its_cpu_limit_ends_without_an_outcome() {
    let guests = Guests::load();
    let cpu = limited(1, Duration::from_secs(300));
    let error = execution_error(resolve(cpu, &probe(&guests, "spin", &Probe::Spin)));
    assert!(
        error.contains("without an outcome")
            && (error.contains("SIGKILL") || error.contains("SIGXCPU")),
        "{error}"
    );
}

#[test]
#[ignore = "requires the test Guest build records"]
fn a_node_data_limit_confines_its_worker() {
    let guests = Guests::load();
    // The same probe passes without a data limit in the end-to-end run (`cli/tests/e2e`).
    let memory = Execution {
        max_data_bytes: Some(16 << 20),
        ..probe(&guests, "memory", &Probe::Memory(8_192))
    };
    let error = execution_error(resolve(Worker::new(binary()), &memory));
    // An allocation fails and the worker aborts: not a seccomp kill (`SIGSYS`).
    assert!(
        error.contains("without an outcome") && error.contains("SIGABRT"),
        "{error}"
    );
}
