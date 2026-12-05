//! The engine on SP1's test Guests: verifying keys, the checks, composition and limits. Requires
//! the Guest build records (see `zkvm-tee-sp1-testkit`):
//! `cargo test --manifest-path sp1/Cargo.toml -p zkvm-tee-sp1-exec --all-features -- --include-ignored`.
use std::sync::{Arc, Mutex, OnceLock};
use zkvm_tee_protocol::ChildRef;
use zkvm_tee_sp1::{AttestRequest, Execution, Tree, public_values_digest};
use zkvm_tee_sp1_core::{
    BackendError, Bounds, CheckError, DigestKind, Engine, ExecError, Limits, NodeInput,
    Observation, Program, Resolved,
};
use zkvm_tee_sp1_exec::{Backend, CoreSetup, InProcess, ReleaseAdapter};
use zkvm_tee_sp1_testkit::{
    Bypass, Guests, bypass_stdin, compose_stdin, compose_values, leaf, leaf_values,
};

/// One engine for every test, so that each Guest's verifying key is derived once.
fn engine() -> &'static Engine<ReleaseAdapter<InProcess>> {
    static ENGINE: OnceLock<Engine<ReleaseAdapter<InProcess>>> = OnceLock::new();
    ENGINE.get_or_init(|| {
        Engine::new(
            ReleaseAdapter::new(InProcess, CoreSetup::new().unwrap()),
            Limits::default(),
        )
    })
}

fn guests() -> &'static Guests {
    static GUESTS: OnceLock<Guests> = OnceLock::new();
    GUESTS.get_or_init(Guests::load)
}

/// The Guests' verifying-key digest words, as the shared engine derives them: once each, since
/// it keeps the programs it has loaded.
#[derive(Clone, Copy)]
struct Keys {
    leaf: [u32; 8],
    bypass: [u32; 8],
    compose: [u32; 8],
}

fn keys() -> Keys {
    static KEYS: OnceLock<Keys> = OnceLock::new();
    *KEYS.get_or_init(|| {
        let guests = guests();
        Keys {
            leaf: vk_words(&guests.leaf),
            bypass: vk_words(&guests.bypass),
            compose: vk_words(&guests.compose),
        }
    })
}

fn resolve_request(request: &AttestRequest) -> Result<Resolved, ExecError> {
    let validated = engine().validate(request).expect("a valid request");
    engine().resolve(&validated, &[])
}

fn resolve(execution: &Execution) -> Result<Resolved, ExecError> {
    resolve_request(&execution.flatten().request)
}

/// The verifying key's digest words of a Guest, as a parent names it.
fn vk_words(elf: &Arc<[u8]>) -> [u32; 8] {
    let request = Execution::new("program", Arc::clone(elf), vec![vec![1]])
        .flatten()
        .request;
    let validated = engine().validate(&request).unwrap();
    engine().program(&validated, 0).unwrap().0.vk_words()
}

fn check_error(result: Result<Resolved, ExecError>) -> CheckError {
    match result {
        Err(ExecError::Check { error, .. }) => error,
        other => panic!("expected a check error, got {other:?}"),
    }
}

#[test]
#[ignore = "requires the SP1 test Guest build records"]
fn leaf_claim_commits_to_public_values() {
    let resolved = resolve(&leaf(guests(), "leaf", b"hello")).unwrap();
    assert_eq!(resolved.public_values, leaf_values(b"hello"));
    assert_eq!(
        resolved.statement.public_values_digest,
        public_values_digest(&leaf_values(b"hello"))
    );
    assert_eq!(resolved.claim_digest, resolved.statement.claim_digest());
    assert_eq!(resolved.nodes[0].verified, 0);
    // An empty message is the leaf's own panic.
    assert_eq!(
        check_error(resolve(&leaf(guests(), "empty", b""))),
        CheckError::ExitCode(1)
    );
}

#[test]
#[ignore = "requires the SP1 test Guest build records"]
fn programs_have_distinct_keys() {
    let Keys {
        leaf,
        bypass,
        compose,
    } = keys();
    assert!(leaf != bypass && bypass != compose && leaf != compose);
}

#[test]
#[ignore = "requires the SP1 test Guest build records"]
fn bypasses_are_rejected() {
    let run = |mode| {
        resolve(&Execution::new(
            "bypass",
            Arc::clone(&guests().bypass),
            bypass_stdin(mode, b"message"),
        ))
    };
    assert_eq!(run(Bypass::Honest).unwrap().public_values, b"message");
    assert_eq!(check_error(run(Bypass::Panic)), CheckError::ExitCode(1));
    for mode in [Bypass::RawWrite, Bypass::Unconstrained] {
        assert!(
            matches!(check_error(run(mode)), CheckError::PublicValues { .. }),
            "{mode:?}"
        );
    }
    assert!(matches!(
        check_error(run(Bypass::Recommit)),
        // The raw commitment comes first: the digest is committed when the Guest halts.
        CheckError::WordConflict {
            kind: DigestKind::PublicValues,
            index: 0,
            first: 0xdead_beef,
            ..
        }
    ));
    assert_eq!(
        check_error(run(Bypass::NoDeferred)),
        CheckError::WordMissing {
            kind: DigestKind::DeferredProofs,
            index: 0
        }
    );
}

#[test]
#[ignore = "requires the SP1 test Guest build records"]
fn instruction_limit_stops_looping_guest() {
    let mut execution = Execution::new(
        "loop",
        Arc::clone(&guests().bypass),
        bypass_stdin(Bypass::Loop, b""),
    );
    execution.max_cycles = Some(100_000);
    match resolve(&execution) {
        Err(ExecError::Execution { node: 0, error }) => {
            assert!(
                error.0.contains("exceeded cycle limit of 100000"),
                "{error}"
            );
        }
        other => panic!("expected the limit, got {other:?}"),
    }
}

/// A compose node over `children`, which verifies the leaves of the messages in `verified`.
fn compose(verified: &[&[u8]], children: Vec<Tree>) -> Execution {
    let leaf_key = keys().leaf;
    let verified: Vec<([u32; 8], Vec<u8>)> = verified
        .iter()
        .map(|message| (leaf_key, leaf_values(message)))
        .collect();
    Execution::new(
        "compose",
        Arc::clone(&guests().compose),
        compose_stdin(&verified),
    )
    .children(children)
}

fn child(message: &[u8]) -> Tree {
    Tree::Execute(leaf(guests(), "leaf", message))
}

#[test]
#[ignore = "requires the SP1 test Guest build records"]
fn composition_backs_every_verified_child_in_order() {
    let verified: [&[u8]; 2] = [b"child A", b"child B"];
    let resolved = resolve(&compose(
        &verified,
        vec![child(b"child A"), child(b"child B")],
    ))
    .unwrap();
    let leaf_key = keys().leaf;
    let children: Vec<([u32; 8], Vec<u8>)> = verified
        .iter()
        .map(|message| (leaf_key, leaf_values(message)))
        .collect();
    assert_eq!(resolved.public_values, compose_values(&children));
    assert_eq!(resolved.nodes.last().unwrap().verified, 2);

    for (label, children) in [
        ("reversed", vec![child(b"child B"), child(b"child A")]),
        ("missing", vec![child(b"child A")]),
        ("other", vec![child(b"child A"), child(b"child C")]),
        (
            "extra",
            vec![child(b"child A"), child(b"child B"), child(b"child B")],
        ),
    ] {
        assert!(
            matches!(
                check_error(resolve(&compose(&verified, children))),
                CheckError::Deferred { .. }
            ),
            "{label}"
        );
    }
    assert!(matches!(
        check_error(resolve(&compose(&verified, Vec::new()))),
        CheckError::Deferred { .. }
    ));
}

#[test]
#[ignore = "requires the SP1 test Guest build records"]
fn repeated_verification_requires_repeated_child_reference() {
    let verified: [&[u8]; 2] = [b"child A", b"child A"];
    // Two executions of the same leaf, and one execution named twice.
    resolve(&compose(
        &verified,
        vec![child(b"child A"), child(b"child A")],
    ))
    .unwrap();
    let flat = compose(&verified, vec![child(b"child A")]).flatten();
    let mut request = flat.request;
    let root = request.nodes.last_mut().unwrap();
    assert_eq!(root.children, [ChildRef::Node(0)]);
    assert!(matches!(
        check_error(resolve_request(&request)),
        CheckError::Deferred { .. }
    ));
    request.nodes.last_mut().unwrap().children = vec![ChildRef::Node(0), ChildRef::Node(0)];
    resolve_request(&request).unwrap();
}

#[test]
#[ignore = "requires the SP1 test Guest build records"]
fn compositions_nest() {
    let inner = compose(&[b"child A"], vec![child(b"child A")]);
    let Keys {
        leaf: leaf_key,
        compose: compose_key,
        ..
    } = keys();
    let inner_values = compose_values(&[(leaf_key, leaf_values(b"child A"))]);
    let outer = Execution::new(
        "outer",
        Arc::clone(&guests().compose),
        compose_stdin(&[(compose_key, inner_values.clone())]),
    )
    .child(Tree::Execute(inner));
    let resolved = resolve(&outer).unwrap();
    assert_eq!(
        resolved.public_values,
        compose_values(&[(compose_key, inner_values)])
    );
    assert_eq!(resolved.nodes.len(), 3);
}

#[test]
#[ignore = "requires the SP1 test Guest build records"]
fn request_budget_accumulates_constrained_cycles_across_nodes() {
    struct Recording(Arc<Mutex<Vec<u64>>>);

    impl Backend for Recording {
        fn execute(
            &self,
            program: &Program,
            input: &NodeInput<'_>,
            bounds: &Bounds,
        ) -> Result<Observation, BackendError> {
            self.0.lock().unwrap().push(bounds.instructions);
            InProcess.execute(program, input, bounds)
        }
    }

    // After the shared keys, so that this engine's own derivation does not compete with them.
    keys();
    let first = leaf(guests(), "leaf", b"hello");
    let first_cycles = resolve(&first).unwrap().nodes[0].stats.cycles;
    let total = first_cycles + 1;
    let limits = Limits {
        max_cycles_total: total,
        ..Limits::default()
    };
    let allowances = Arc::new(Mutex::new(Vec::new()));
    let engine = Engine::new(
        ReleaseAdapter::new(
            Recording(Arc::clone(&allowances)),
            CoreSetup::new().unwrap(),
        ),
        limits,
    );
    let request = compose(&[b"hello"], vec![Tree::Execute(first)])
        .flatten()
        .request;
    let validated = engine.validate(&request).unwrap();
    assert!(matches!(
        engine.resolve(&validated, &[]),
        Err(ExecError::Execution { node: 1, .. })
    ));
    assert_eq!(*allowances.lock().unwrap(), [total, 1]);

    // A zero node allowance is refused before the backend, even though request cycles remain.
    allowances.lock().unwrap().clear();
    let mut request = request;
    request.nodes[0].max_cycles = Some(0);
    let validated = engine.validate(&request).unwrap();
    assert!(matches!(
        engine.resolve(&validated, &[]),
        Err(ExecError::Budget { node: 0 })
    ));
    assert!(allowances.lock().unwrap().is_empty());
}
