//! The emulator on the test Guests: claims, checks and limits. Requires the Guest build
//! records (see `zkvm-tee-risc0-testkit`):
//! `cargo test --manifest-path risc0/Cargo.toml -p zkvm-tee-risc0-exec --features execute -- --include-ignored`.
use risc0_binfmt::ProgramBinary;
use risc0_zkvm::{
    Assumption, Assumptions, ExecutorEnv, ExecutorImpl, ExitCode, MaybePruned, NullSegmentRef,
    Output, ReceiptClaim, compute_image_id,
    sha::{Digest, Digestible},
};
use zkvm_tee_risc0::{Execution, Tree, journal_digest};
use zkvm_tee_risc0_core::{CheckError, Engine, ExecError, Limits, Resolved};
use zkvm_tee_risc0_exec::{InProcess, ReleaseAdapter, from_risc0, load_program, to_risc0};
use zkvm_tee_risc0_testkit::{
    Bypass, Guests, Probe, Tail, bypass, compose, compose_journal, context_journal,
    journal_pattern, leaf, leaf_target, nested, probe,
};

fn resolve_with(limits: Limits, execution: &Execution) -> Result<Resolved, ExecError> {
    let engine = Engine::new(ReleaseAdapter(InProcess), limits);
    let flat = execution.flatten();
    let validated = engine.validate(&flat.request).expect("valid request");
    engine.resolve(&validated, &[])
}

fn resolve(execution: &Execution) -> Result<Resolved, ExecError> {
    resolve_with(Limits::default(), execution)
}

fn execution_error(result: Result<Resolved, ExecError>) -> (usize, String) {
    match result {
        Err(ExecError::Execution { node, error }) => (node, error.0),
        other => panic!("expected an execution error, got {other:?}"),
    }
}

#[test]
#[ignore = "requires the test Guest build records"]
fn image_id_comes_from_the_executed_program_and_the_keccak_root_is_closed() {
    let guests = Guests::load();
    let resolved = resolve(&leaf(&guests, "leaf", 1, b"m")).unwrap();
    assert_eq!(resolved.image_id, guests.leaf.image_id);
    assert_eq!(
        resolved.image_id,
        from_risc0(compute_image_id(&guests.leaf.program).unwrap())
    );
    assert_eq!(resolved.journal, leaf_target(&[1; 32], b"m"));
    assert_eq!(
        resolved.claim_digest,
        from_risc0(
            ReceiptClaim::ok(to_risc0(resolved.image_id), resolved.journal.clone()).digest()
        )
    );
    // The keccak accelerator recorded a root assumption that the executor closed itself.
    let node = &resolved.nodes[0];
    assert_eq!((node.assumptions_recorded, node.assumptions_closed), (1, 0));
}

#[test]
#[ignore = "requires the test Guest build records"]
fn a_user_elf_is_wrapped_in_the_same_kernel() {
    let guests = Guests::load();
    let user_elf = ProgramBinary::decode(&guests.leaf.program)
        .unwrap()
        .user_elf
        .to_vec();
    let program = load_program(&user_elf, Limits::default().max_image_bytes).unwrap();
    assert_eq!(program.image_id, guests.leaf.image_id);
    let execution = Execution::new("leaf", user_elf, leaf(&guests, "", 1, b"m").stdin);
    assert_eq!(resolve(&execution).unwrap().image_id, guests.leaf.image_id);
}

#[test]
#[ignore = "requires the test Guest build records"]
fn nested_composition_resolves_every_node_to_its_ok_claim() {
    let guests = Guests::load();
    let (request, journal) = nested(&guests);
    let resolved = resolve(&request).unwrap();
    assert_eq!(resolved.journal, journal);
    assert_eq!(
        resolved.claim_digest,
        from_risc0(ReceiptClaim::ok(to_risc0(guests.compose.image_id), journal).digest())
    );
    // leaf-a, leaf-b, mid, root.
    let images: Vec<_> = resolved.nodes.iter().map(|node| node.image_id).collect();
    let (leaf_image, compose_image) = (guests.leaf.image_id, guests.compose.image_id);
    assert_eq!(
        images,
        [leaf_image, leaf_image, compose_image, compose_image]
    );
    let closed: Vec<_> = resolved
        .nodes
        .iter()
        .map(|node| node.assumptions_closed)
        .collect();
    assert_eq!(closed, [0, 0, 1, 2]);
    assert_eq!(
        resolved.nodes[1].claim_digest,
        from_risc0(
            ReceiptClaim::ok(to_risc0(leaf_image), leaf_target(&[2; 32], b"pay:bob")).digest()
        )
    );
}

#[test]
#[ignore = "requires the test Guest build records"]
fn a_substituted_child_fails_closed() {
    let guests = Guests::load();
    let requirements = vec![
        (guests.leaf.image_id, leaf_target(&[1; 32], b"a")),
        (guests.leaf.image_id, leaf_target(&[2; 32], b"b")),
    ];
    // The host sends the second child twice: its claim is derived twice, the first stays open.
    let second = leaf(&guests, "leaf-b", 2, b"b");
    let request = compose(
        &guests,
        "root",
        &requirements,
        Tail::None,
        vec![Tree::Execute(second.clone()), Tree::Execute(second)],
    );
    let (node, error) = execution_error(resolve(&request));
    assert_eq!(node, 2);
    assert!(
        error.contains("no receipt found to resolve assumption"),
        "{error}"
    );
    // A program with another image cannot stand in for the leaf either.
    let wrong = Execution::new(
        "not-a-leaf",
        guests.compose.program.clone(),
        zkvm_tee_risc0_testkit::compose_stdin(&[], Tail::None),
    );
    let request = compose(
        &guests,
        "root",
        &requirements[..1],
        Tail::None,
        vec![Tree::Execute(wrong)],
    );
    assert_eq!(execution_error(resolve(&request)).0, 1);
}

#[test]
#[ignore = "requires the test Guest build records"]
fn verify_assumption2_cannot_leave_a_claim_open() {
    let guests = Guests::load();
    let requirement = vec![(guests.leaf.image_id, leaf_target(&[1; 32], b"a"))];
    let foreign = Digest::from([0x5a; 32]);
    // The executor accepts the call; the session claim lists it, and the check refuses.
    let request = compose(
        &guests,
        "root",
        &requirement,
        Tail::Unresolved(from_risc0(foreign)),
        vec![Tree::Execute(leaf(&guests, "leaf", 1, b"a"))],
    );
    match resolve(&request) {
        Err(ExecError::Check {
            node: 1,
            error: CheckError::Unresolved(assumption),
        }) => assert_eq!(
            (assumption.claim, assumption.control_root),
            (from_risc0(foreign), zkvm_tee_types::Digest::ZERO)
        ),
        other => panic!("expected an unresolved assumption, got {other:?}"),
    }
    // The same call naming the child's claim is closed like `env::verify`.
    let child =
        ReceiptClaim::ok(to_risc0(guests.leaf.image_id), leaf_target(&[1; 32], b"a")).digest();
    let request = compose(
        &guests,
        "root",
        &requirement,
        Tail::Unresolved(from_risc0(child)),
        vec![Tree::Execute(leaf(&guests, "leaf", 1, b"a"))],
    );
    assert_eq!(
        resolve(&request).unwrap().journal,
        compose_journal(&requirement)
    );
}

/// `Output { sha256(journal), assumptions with control root 0 }.digest()`.
fn output_digest(journal: &[u8], assumptions: &[Digest]) -> Digest {
    Output {
        journal: MaybePruned::Pruned(to_risc0(journal_digest(journal))),
        assumptions: Assumptions(
            assumptions
                .iter()
                .map(|claim| {
                    Assumption {
                        claim: *claim,
                        control_root: Digest::ZERO,
                    }
                    .into()
                })
                .collect(),
        )
        .into(),
    }
    .digest()
}

#[test]
#[ignore = "requires the test Guest build records"]
fn an_output_built_outside_env_is_refused() {
    let guests = Guests::load();
    let journal = b"pay:mallory".to_vec();
    let ok = ReceiptClaim::ok(to_risc0(guests.bypass.image_id), journal.clone()).digest();
    let honest = resolve(&bypass(&guests, "commit", &Bypass::Commit(journal.clone()))).unwrap();
    assert_eq!(honest.claim_digest, from_risc0(ok));

    let foreign = Digest::from([0x5a; 32]);
    let cases = [
        (
            Bypass::UnhashedJournal(journal.clone()),
            output_digest(&[], &[]),
        ),
        (
            Bypass::UnlistedAssumption(from_risc0(foreign), journal.clone()),
            output_digest(&journal, &[foreign]),
        ),
    ];
    for (mode, guest_output) in cases {
        let request = bypass(&guests, "bypass", &mode);
        // On its own, the executor's session claim is the honest `ok` claim.
        let env = ExecutorEnv::builder()
            .write_slice(&request.stdin)
            .build()
            .unwrap();
        let session = ExecutorImpl::from_elf(env, &request.program)
            .unwrap()
            .run_with_callback(|_| Ok(Box::new(NullSegmentRef)))
            .unwrap();
        assert_eq!(session.exit_code, ExitCode::Halted(0));
        assert_eq!(session.claim().unwrap().digest(), ok, "{mode:?}");
        // The circuit proves the Guest's own output, which differs; the check refuses.
        match resolve(&request) {
            Err(ExecError::Check {
                error:
                    CheckError::Output {
                        committed,
                        recorded,
                    },
                ..
            }) => {
                assert_eq!(committed, from_risc0(guest_output), "{mode:?}");
                assert_eq!(
                    recorded,
                    from_risc0(output_digest(&journal, &[])),
                    "{mode:?}"
                );
            }
            other => panic!("{mode:?}: expected an output mismatch, got {other:?}"),
        }
    }
}

#[test]
#[ignore = "requires the test Guest build records"]
fn only_ok_claims_can_be_assumed() {
    let guests = Guests::load();
    let target = leaf_target(&[1; 32], b"a");
    let parent = |exit| {
        probe(
            &guests,
            "integrity",
            &Probe::Integrity {
                exit,
                image: guests.leaf.image_id,
                journal: target.clone(),
            },
        )
        .child(Tree::Execute(leaf(&guests, "leaf", 1, b"a")))
    };
    // `verify_integrity` of the child's own `ok` claim is closed by the child.
    let resolved = resolve(&parent(0)).unwrap();
    assert_eq!(
        resolved.journal,
        [&[0][..], guests.leaf.image_id.as_bytes()].concat()
    );
    // The same program and journal with exit code 1 is another claim. No child yields it,
    // since every child must halt with 0, so the parent fails.
    let (node, error) = execution_error(resolve(&parent(1)));
    assert_eq!(node, 1);
    assert!(error.contains("no receipt found"), "{error}");
}

#[test]
#[ignore = "requires the test Guest build records"]
fn arguments_and_environment_reach_the_guest() {
    let guests = Guests::load();
    let mut execution = probe(&guests, "context", &Probe::Context("ZKVM_TEE_PROBE".into()));
    execution.args = vec!["a".into(), "bc".into()];
    execution.env = vec![("ZKVM_TEE_PROBE".into(), "value".into())];
    assert_eq!(
        resolve(&execution).unwrap().journal,
        context_journal(&["a", "bc"], Some("value"))
    );
    execution.env.clear();
    assert_eq!(
        resolve(&execution).unwrap().journal,
        context_journal(&["a", "bc"], None)
    );
}

#[test]
#[ignore = "requires the test Guest build records"]
fn output_streams_are_captured_and_bounded() {
    let guests = Guests::load();
    let execution = probe(&guests, "output", &Probe::Output(b"hello world".to_vec()));
    let resolved = resolve(&execution).unwrap();
    let node = &resolved.nodes[0];
    assert_eq!(
        (node.stdout.as_slice(), node.stderr.as_slice()),
        (&b"hello world"[..], &b"hello world"[..])
    );
    // Captured output is not part of the claim.
    assert_eq!(resolved.journal, 11_u32.to_be_bytes());
    // Past the limit the write fails, and the execution with it.
    let limits = Limits {
        max_output_capture: 4,
        ..Limits::default()
    };
    let (node, error) = execution_error(resolve_with(limits, &execution));
    assert_eq!(node, 0);
    assert!(error.contains("output exceeds the 4-byte limit"), "{error}");
}

#[test]
#[ignore = "requires the test Guest build records"]
fn cycle_limits_stop_a_guest_that_never_halts() {
    let guests = Guests::load();
    let spin = probe(&guests, "spin", &Probe::Spin);
    let limits = Limits {
        max_user_cycles_per_node: 1 << 20,
        ..Limits::default()
    };
    let (node, error) = execution_error(resolve_with(limits, &spin));
    assert_eq!(node, 0);
    assert!(error.contains("Session limit exceeded"), "{error}");
    // A request may lower a node's limit, never raise it.
    let mut lowered = spin.clone();
    lowered.max_user_cycles = Some(1 << 16);
    let (_, error) = execution_error(resolve(&lowered));
    assert!(error.contains(&format!("{}", 1 << 16)), "{error}");
}

#[test]
#[ignore = "requires the test Guest build records"]
fn the_segment_limit_bounds_paging_that_the_session_limit_misses() {
    let guests = Guests::load();
    // 4096 fresh pages: a few user cycles each, but every page-in costs paging cycles.
    let memory = probe(&guests, "memory", &Probe::Memory(4_096));
    let resolved = resolve(&memory).unwrap();
    let stats = resolved.nodes[0].stats;
    println!(
        "memory probe: user {} / paging {} / total {} cycles, {} segments",
        stats.user_cycles, stats.paging_cycles, stats.total_cycles, stats.segments
    );
    assert!(stats.paging_cycles > 10 * stats.user_cycles, "{stats:?}");
    assert!(stats.user_cycles < 1 << 20, "{stats:?}");
    let limits = Limits {
        max_segments_per_node: stats.segments - 1,
        ..Limits::default()
    };
    let (_, error) = execution_error(resolve_with(limits, &memory));
    assert!(error.contains("segment limit exceeded"), "{error}");
}

#[test]
#[ignore = "requires the test Guest build records"]
fn a_large_journal_is_the_claim_journal() {
    let guests = Guests::load();
    let resolved = resolve(&probe(&guests, "journal", &Probe::Journal(1 << 20))).unwrap();
    assert_eq!(resolved.journal, journal_pattern(1 << 20));
    assert_eq!(
        resolved.claim_digest,
        from_risc0(
            ReceiptClaim::ok(to_risc0(guests.probe.image_id), journal_pattern(1 << 20)).digest()
        )
    );
}

#[test]
#[ignore = "requires the test Guest build records"]
fn the_request_cycle_budget_spans_nodes() {
    let guests = Guests::load();
    // The first node of `nested`, alone.
    let first = resolve(&leaf(&guests, "leaf-a", 1, b"pay:alice"))
        .unwrap()
        .nodes[0]
        .stats
        .user_cycles;
    let (request, _) = nested(&guests);
    // Enough for the first node only: the second gets a one-cycle limit.
    let limits = Limits {
        max_user_cycles_total: first + 1,
        ..Limits::default()
    };
    let (node, error) = execution_error(resolve_with(limits, &request));
    assert_eq!(node, 1);
    assert!(error.contains("Session limit exceeded"), "{error}");
}

#[test]
#[ignore = "requires the test Guest build records"]
fn a_node_ends_within_its_user_cycle_limit() {
    let guests = Guests::load();
    let execution = leaf(&guests, "leaf-a", 1, b"pay:alice");
    let used = resolve(&execution).unwrap().nodes[0].stats.user_cycles;
    // The enclave's limit of a node, the request's limit of the node, and the request's budget.
    let limited = |limit: u64| {
        let mut lowered = execution.clone();
        lowered.max_user_cycles = Some(limit);
        [
            resolve_with(
                Limits {
                    max_user_cycles_per_node: limit,
                    ..Limits::default()
                },
                &execution,
            ),
            resolve(&lowered),
            resolve_with(
                Limits {
                    max_user_cycles_total: limit,
                    ..Limits::default()
                },
                &execution,
            ),
        ]
    };
    for result in limited(used) {
        assert_eq!(result.unwrap().nodes[0].stats.user_cycles, used);
    }
    // One cycle short, the executor still completes the execution: the instruction that ends
    // it counts two cycles after the executor's last comparison with the limit.
    for result in limited(used - 1) {
        assert_eq!(
            result.unwrap_err(),
            ExecError::Overrun {
                node: 0,
                user_cycles: used,
                limit: used - 1,
            }
        );
    }
}

/// The keccak root of one batch, as the executor records it for `data`.
fn keccak_root(guests: &Guests, data: &[u8]) -> Assumption {
    let execution = probe(guests, "keccak", &Probe::Keccak(data.to_vec()));
    let env = ExecutorEnv::builder()
        .write_slice(&execution.stdin)
        .build()
        .unwrap();
    let session = ExecutorImpl::from_elf(env, &execution.program)
        .unwrap()
        .run_with_callback(|_| Ok(Box::new(NullSegmentRef)))
        .unwrap();
    assert_eq!(session.assumptions.len(), 1, "one keccak batch");
    session.assumptions[0].0.clone()
}

#[test]
#[ignore = "requires the test Guest build records"]
fn a_keccak_root_alias_is_refused() {
    let guests = Guests::load();
    let data = b"alias".to_vec();
    let root = keccak_root(&guests, &data);
    assert_ne!(root.control_root, Digest::ZERO);
    // The honest batch: one root assumption, closed by the executor.
    let honest = resolve(&probe(&guests, "keccak", &Probe::Keccak(data.clone()))).unwrap();
    let node = &honest.nodes[0];
    assert_eq!((node.assumptions_recorded, node.assumptions_closed), (1, 0));

    // The Guest also declares `(root, 0)`. The executor matches it with the cached `(root, K)`
    // and drops it with the keccak root, so its session claim alone is the `ok` claim.
    let alias = probe(
        &guests,
        "alias",
        &Probe::Alias {
            claim: from_risc0(root.claim),
            control_root: from_risc0(root.control_root),
            data,
        },
    );
    let env = ExecutorEnv::builder()
        .write_slice(&alias.stdin)
        .build()
        .unwrap();
    let session = ExecutorImpl::from_elf(env, &alias.program)
        .unwrap()
        .run_with_callback(|_| Ok(Box::new(NullSegmentRef)))
        .unwrap();
    assert_eq!(
        session.claim().unwrap().digest(),
        ReceiptClaim::ok(to_risc0(guests.probe.image_id), honest.journal.clone()).digest()
    );
    // No receipt resolves `(root, 0)` for the prover, and the check refuses it.
    match resolve(&alias) {
        Err(ExecError::Check {
            node: 0,
            error: CheckError::Alias(recorded),
        }) => {
            let claim = from_risc0(root.claim);
            assert_eq!(
                recorded.declared,
                zkvm_tee_risc0_core::Assumption {
                    claim,
                    control_root: zkvm_tee_types::Digest::ZERO,
                }
            );
            assert_eq!(
                recorded.matched,
                Some(zkvm_tee_risc0_core::Assumption {
                    claim,
                    control_root: from_risc0(root.control_root),
                })
            );
        }
        other => panic!("expected an alias, got {other:?}"),
    }
}

#[test]
fn an_undecodable_program_is_refused_before_execution() {
    let execution = Execution::new("garbage", b"R0BF garbage".to_vec(), Vec::new());
    assert!(matches!(
        resolve(&execution),
        Err(ExecError::Program { program: 0, .. })
    ));
}

/// Where [`executable`] loads its words.
const TEXT: u32 = 0x0002_0000;
/// The word of an `ecall` with every other field zero, the one that the circuit takes.
const ECALL: u32 = 0x0000_0073;

/// A 32-bit RISC-V executable of one segment, `words` at [`TEXT`].
fn executable(words: &[u32]) -> Vec<u8> {
    let body: Vec<u8> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
    let len = u32::try_from(body.len()).unwrap();
    let mut elf = b"\x7fELF\x01\x01\x01\x00".to_vec();
    elf.extend_from_slice(&[0; 8]);
    // ET_EXEC, EM_RISCV, version 1, the entry, the program headers right after this header.
    for half in [2_u16, 243] {
        elf.extend_from_slice(&half.to_le_bytes());
    }
    for word in [1, TEXT, 52, 0, 0] {
        elf.extend_from_slice(&word.to_le_bytes());
    }
    for half in [52_u16, 32, 1, 0, 0, 0] {
        elf.extend_from_slice(&half.to_le_bytes());
    }
    // One PT_LOAD, readable, writable and executable.
    for word in [1, 52 + 32, TEXT, TEXT, len, len, 7, 4] {
        elf.extend_from_slice(&word.to_le_bytes());
    }
    elf.extend_from_slice(&body);
    elf
}

/// A user program that jumps to its next instruction with a `jalr` of `funct3`, then halts with
/// an empty journal through an ecall of the word `ecall`.
fn jumps_and_halts(funct3: u32, ecall: u32) -> Vec<u32> {
    let i_type = |imm: u32, rs1: u32, funct3: u32, rd: u32, opcode: u32| {
        (imm << 20) | (rs1 << 15) | (funct3 << 12) | (rd << 7) | opcode
    };
    let addi = |rd: u32, rs1: u32, imm: u32| i_type(imm, rs1, 0, rd, 0x13);
    // auipc rd, 0
    let auipc = |rd: u32| (rd << 7) | 0x17;
    let (t0, t1, a0, a1) = (5, 6, 10, 11);
    let mut words = vec![
        auipc(a1),
        // a1: the output digest below
        addi(a1, a1, 0x40),
        auipc(t1),
        // to the next instruction
        i_type(8, t1, funct3, 0, 0x67),
        // t0: ecall::HALT; a0: halt::TERMINATE with exit code 0
        addi(t0, 0, 0),
        addi(a0, 0, 0),
        ecall,
    ];
    words.resize(16, 0x0000_0013);
    words.extend(output_digest(b"", &[]).as_words());
    words
}

#[test]
fn instruction_words_that_the_circuit_does_not_take_are_refused() {
    let run = |funct3, ecall| {
        let program = executable(&jumps_and_halts(funct3, ecall));
        resolve(&Execution::new("words", program, Vec::new()))
    };
    assert_eq!(run(0, ECALL).unwrap().journal, Vec::<u8>::new());
    // A jalr whose funct3 is not zero, and an ecall with a destination or a source register.
    for (funct3, ecall) in [(1, ECALL), (7, ECALL), (0, 0x0000_0873), (0, 0x0000_8073)] {
        let (node, error) = execution_error(run(funct3, ecall));
        assert_eq!(node, 0);
        assert!(error.contains("IllegalInstruction"), "{error}");
    }
}
