//! The worker backend on SP1's test Guests: the confined worker binary of SP1's enclave workspace
//! observes what the in-process executor does, under the worker's resource limits and seccomp
//! filters, and its limits stop what they should. Requires the Guest build records (see
//! `zkvm-tee-sp1-testkit`) and the separately built worker:
//! `cargo build --manifest-path sp1/enclave/Cargo.toml -p zkvm-tee-sp1-worker-bin`.
//! `ZKVM_TEE_SP1_WORKER_BIN` selects the worker binary; otherwise the enclave workspace's target is
//! used.
use std::{
    path::PathBuf,
    sync::{Arc, OnceLock},
};
use zkvm_tee_sp1::{Execution, Tree};
use zkvm_tee_sp1_core::{CheckError, DigestKind, Engine, ExecError, Limits, Resolved};
use zkvm_tee_sp1_exec::{Backend, CoreSetup, InProcess, ReleaseAdapter};
use zkvm_tee_sp1_testkit::{
    Bypass, Guests, Probe, bypass_stdin, compose_stdin, leaf, leaf_values, probe,
};
use zkvm_tee_worker::Worker;

fn binary() -> PathBuf {
    let binary = std::env::var_os("ZKVM_TEE_SP1_WORKER_BIN").map_or_else(
        || {
            let profile = if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            };
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../enclave/target")
                .join(profile)
                .join("zkvm-tee-sp1-worker")
        },
        PathBuf::from,
    );
    assert!(
        binary.is_file(),
        "worker binary not found at {}; build zkvm-tee-sp1-worker-bin with \
         --manifest-path sp1/enclave/Cargo.toml, or set ZKVM_TEE_SP1_WORKER_BIN to its path",
        binary.display()
    );
    binary
}

fn guests() -> &'static Guests {
    static GUESTS: OnceLock<Guests> = OnceLock::new();
    GUESTS.get_or_init(Guests::load)
}

fn engine<B: Backend>(backend: B, limits: Limits) -> Engine<ReleaseAdapter<B>> {
    Engine::new(
        ReleaseAdapter::new(backend, CoreSetup::new().unwrap()),
        limits,
    )
}

fn in_process() -> &'static Engine<ReleaseAdapter<InProcess>> {
    static ENGINE: OnceLock<Engine<ReleaseAdapter<InProcess>>> = OnceLock::new();
    ENGINE.get_or_init(|| engine(InProcess, Limits::default()))
}

fn worker() -> &'static Engine<ReleaseAdapter<Worker>> {
    static ENGINE: OnceLock<Engine<ReleaseAdapter<Worker>>> = OnceLock::new();
    ENGINE.get_or_init(|| engine(Worker::new(binary()), Limits::default()))
}

fn resolve<B: Backend>(
    engine: &Engine<ReleaseAdapter<B>>,
    execution: &Execution,
) -> Result<Resolved, ExecError> {
    let request = execution.flatten().request;
    let validated = engine.validate(&request).expect("valid request");
    engine.resolve(&validated, &[])
}

/// A compose node over leaves of `messages`, in order.
fn composition(messages: &[&[u8]]) -> Execution {
    let request = leaf(guests(), "key", b"key").flatten().request;
    let validated = in_process().validate(&request).unwrap();
    let leaf_key = in_process().program(&validated, 0).unwrap().0.vk_words();
    let verified: Vec<([u32; 8], Vec<u8>)> = messages
        .iter()
        .map(|message| (leaf_key, leaf_values(message)))
        .collect();
    Execution::new(
        "compose",
        Arc::clone(&guests().compose),
        compose_stdin(&verified),
    )
    .children(
        messages
            .iter()
            .map(|message| Tree::Execute(leaf(guests(), "leaf", message))),
    )
}

fn bypass(mode: Bypass) -> Execution {
    Execution::new(
        "bypass",
        Arc::clone(&guests().bypass),
        bypass_stdin(mode, b"message"),
    )
}

#[test]
#[ignore = "requires the SP1 test Guest build records and the worker binary"]
fn a_worker_observes_what_the_executor_does_in_process() {
    let compose = composition(&[b"child A", b"child B"]);
    for execution in [
        leaf(guests(), "leaf", b"hello"),
        bypass(Bypass::Honest),
        compose,
    ] {
        let expected = resolve(in_process(), &execution).unwrap();
        let actual = resolve(worker(), &execution).unwrap();
        assert_eq!(actual.claim_digest, expected.claim_digest);
        assert_eq!(actual.statement, expected.statement);
        assert_eq!(actual.public_values, expected.public_values);
        for (actual, expected) in actual.nodes.iter().zip(&expected.nodes) {
            assert_eq!(
                (actual.claim_digest, actual.verified, actual.stats.cycles),
                (
                    expected.claim_digest,
                    expected.verified,
                    expected.stats.cycles
                )
            );
        }
    }
}

#[test]
#[ignore = "requires the SP1 test Guest build records and the worker binary"]
fn a_worker_reports_what_the_checks_refuse() {
    type Expected = fn(&CheckError) -> bool;
    let cases: [(Bypass, Expected); 4] = [
        (Bypass::Panic, |error: &CheckError| {
            *error == CheckError::ExitCode(1)
        }),
        (Bypass::RawWrite, |error: &CheckError| {
            matches!(error, CheckError::PublicValues { .. })
        }),
        (Bypass::Recommit, |error: &CheckError| {
            matches!(
                error,
                CheckError::WordConflict {
                    kind: DigestKind::PublicValues,
                    index: 0,
                    ..
                }
            )
        }),
        (Bypass::NoDeferred, |error: &CheckError| {
            *error
                == CheckError::WordMissing {
                    kind: DigestKind::DeferredProofs,
                    index: 0,
                }
        }),
    ];
    for (mode, expected) in cases {
        match resolve(worker(), &bypass(mode)) {
            Err(ExecError::Check { error, .. }) => assert!(expected(&error), "{mode:?}: {error}"),
            other => panic!("{mode:?}: expected a check error, got {other:?}"),
        }
    }
}

#[test]
#[ignore = "requires the SP1 test Guest build records and the worker binary"]
fn a_worker_keeps_the_instruction_limit() {
    let mut execution = bypass(Bypass::Loop);
    execution.max_cycles = Some(100_000);
    match resolve(worker(), &execution) {
        Err(ExecError::Execution { node: 0, error }) => {
            assert!(
                error.0.contains("exceeded cycle limit of 100000"),
                "{error}"
            );
        }
        other => panic!("expected the instruction limit, got {other:?}"),
    }
}

fn execution_error(result: Result<Resolved, ExecError>) -> String {
    match result {
        Err(ExecError::Execution { error, .. }) => error.0,
        other => panic!("expected an execution error, got {other:?}"),
    }
}

#[test]
#[ignore = "requires the SP1 test Guest build records and the worker binary"]
fn the_guest_memory_bound_counts_the_words_a_guest_writes() {
    let engine = engine(
        Worker::new(binary()),
        Limits {
            max_memory_bytes: 64 << 20,
            ..Limits::default()
        },
    );
    let fits = Probe::Fill(32 << 20);
    let resolved = resolve(&engine, &probe(guests(), "fill", fits)).unwrap();
    assert_eq!(resolved.public_values, fits.values());
    let error = execution_error(resolve(
        &engine,
        &probe(guests(), "fill", Probe::Fill(128 << 20)),
    ));
    assert!(error.contains("too much memory"), "{error}");
}

#[test]
#[ignore = "requires the SP1 test Guest build records and the worker binary"]
fn a_node_data_limit_bounds_what_the_guest_memory_bound_does_not() {
    // One word in each 2 MiB region counts as one word against the Guest memory bound, but the
    // executor holds a page of 2^18 entries for it, 6 MiB: only the node's data limit stops the
    // executor's memory. Without one, 64 regions take 384 MiB.
    let scatter = |regions, max_data_bytes| Execution {
        max_data_bytes,
        ..probe(guests(), "scatter", Probe::Scatter(regions))
    };
    let resolved = resolve(worker(), &scatter(64, None)).unwrap();
    assert_eq!(resolved.public_values, Probe::Scatter(64).values());
    let resolved = resolve(worker(), &scatter(16, Some(256 << 20))).unwrap();
    assert_eq!(resolved.public_values, Probe::Scatter(16).values());
    let error = execution_error(resolve(worker(), &scatter(64, Some(256 << 20))));
    assert!(
        error.contains("without an outcome") && error.contains("SIGABRT"),
        "{error}"
    );
}

#[test]
#[ignore = "requires the SP1 test Guest build records and the worker binary"]
fn a_job_beyond_its_node_data_limit_is_not_read() {
    // The job alone does not fit the data limit: the worker cannot read it and ends without an
    // outcome (exit code 4), not by a seccomp kill (`SIGSYS`).
    let execution = Execution {
        max_data_bytes: Some(32 << 20),
        ..leaf(guests(), "leaf", &vec![7; 40 << 20])
    };
    let error = execution_error(resolve(worker(), &execution));
    assert!(
        error.contains("without an outcome") && !error.contains("SIGSYS"),
        "{error}"
    );
}
