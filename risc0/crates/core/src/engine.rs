//! Resolution of a request DAG.
use crate::{
    Limits,
    adapter::{
        Adapter, BackendError, Bounds, NodeInput, Program, ProgramError, RecordedOutput, Stats,
    },
    check::{CheckError, check},
    validate::{RequestError, Validated, validate},
};
use std::{
    collections::BTreeSet,
    fmt,
    sync::{Arc, Mutex, PoisonError},
};
use zkvm_tee_exec_commons::ProgramCache;
use zkvm_tee_protocol::{ChildRef, ErrorCode, ErrorReport};
use zkvm_tee_risc0::{AttestRequest, Attested, NodeReport, Risc0};
use zkvm_tee_types::{Digest, Evidence, TeeReceipt};

/// One executed node.
#[derive(Clone, Debug)]
pub struct NodeOutcome {
    pub claim_digest: Digest,
    pub image_id: Digest,
    pub journal_len: usize,
    pub stats: Stats,
    pub assumptions_recorded: usize,
    pub assumptions_closed: usize,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// The root's unconditional claim, after every node passed [`check`](crate::check).
#[derive(Clone, Debug)]
pub struct Resolved {
    /// `ReceiptClaim::ok(image_id, journal).digest()`.
    pub claim_digest: Digest,
    pub image_id: Digest,
    pub journal: Vec<u8>,
    /// In request order.
    pub nodes: Vec<NodeOutcome>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecError {
    /// The caller passed a different number of claims than the request has peers.
    PeerClaims {
        expected: usize,
        actual: usize,
    },
    Program {
        program: usize,
        error: ProgramError,
    },
    /// The request's user-cycle or segment budget was spent before this node.
    Budget {
        node: usize,
    },
    /// The node ended past its user-cycle limit, its own or what remained of the request's
    /// budget. The executor compares its count with the limit before each instruction, and one
    /// instruction can count more than one cycle, so an execution can end past its limit.
    Overrun {
        node: usize,
        user_cycles: u64,
        limit: u64,
    },
    Execution {
        node: usize,
        error: BackendError,
    },
    Check {
        node: usize,
        error: CheckError,
    },
}

impl ExecError {
    /// The node the error is about, if any.
    #[must_use]
    pub const fn node(&self) -> Option<usize> {
        match self {
            Self::Budget { node }
            | Self::Overrun { node, .. }
            | Self::Execution { node, .. }
            | Self::Check { node, .. } => Some(*node),
            Self::PeerClaims { .. } | Self::Program { .. } => None,
        }
    }
}

impl fmt::Display for ExecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PeerClaims { expected, actual } => {
                write!(f, "{actual} peer claims for {expected} peers")
            }
            Self::Program { program, error } => write!(f, "program {program}: {error}"),
            Self::Budget { node } => write!(f, "node {node}: request cycle budget spent"),
            Self::Overrun {
                node,
                user_cycles,
                limit,
            } => write!(
                f,
                "node {node}: {user_cycles} user cycles, past the limit of {limit}"
            ),
            Self::Execution { node, error } => write!(f, "node {node}: execution failed: {error}"),
            Self::Check { node, error } => write!(f, "node {node}: {error}"),
        }
    }
}

impl std::error::Error for ExecError {}

/// Executes and checks request DAGs. Shared by all requests of an enclave.
pub struct Engine<A> {
    adapter: A,
    limits: Limits,
    cache: Mutex<ProgramCache<Program>>,
}

impl<A: Adapter> Engine<A> {
    #[must_use]
    pub fn new(adapter: A, limits: Limits) -> Self {
        let cache = Mutex::new(ProgramCache::new(limits.max_cached_programs));
        Self {
            adapter,
            limits,
            cache,
        }
    }

    #[must_use]
    pub const fn limits(&self) -> &Limits {
        &self.limits
    }

    /// # Errors
    /// See [`validate`].
    pub fn validate<'r>(&self, request: &'r AttestRequest) -> Result<Validated<'r>, RequestError> {
        validate(request, &self.limits)
    }

    /// Load a request program, from the cache when the same blob was loaded before.
    /// # Errors
    /// See [`Adapter::load`].
    pub fn program(
        &self,
        request: &Validated<'_>,
        index: usize,
    ) -> Result<Arc<Program>, ExecError> {
        let digest = request.program_digest(index);
        let cache = || self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(program) = cache().get(&digest) {
            return Ok(program);
        }
        let program = Arc::new(
            self.adapter
                .load(
                    &request.request().programs[index].0,
                    self.limits.max_image_bytes,
                )
                .map_err(|error| ExecError::Program {
                    program: index,
                    error,
                })?,
        );
        cache().insert(digest, Arc::clone(&program));
        Ok(program)
    }

    /// Execute every node in request order and check it. A node may assume only the claims of
    /// its children: earlier nodes, already checked, and peers' claims, which `peer_claims`
    /// gives in request order. The caller must have admitted them from their claim documents.
    /// # Errors
    /// The first node that fails, or a program that does not load.
    /// # Panics
    /// Never: validation proved every index in range and the request non-empty.
    pub fn resolve(
        &self,
        request: &Validated<'_>,
        peer_claims: &[Digest],
    ) -> Result<Resolved, ExecError> {
        let nodes = &request.request().nodes;
        if peer_claims.len() != request.request().peers.len() {
            return Err(ExecError::PeerClaims {
                expected: request.request().peers.len(),
                actual: peer_claims.len(),
            });
        }
        // Only nodes that passed the checks: a later node's children are among them.
        let mut outcomes: Vec<NodeOutcome> = Vec::with_capacity(nodes.len());
        let mut spent = 0_u64;
        let mut spent_segments = 0_u64;
        let mut journal = Vec::new();
        for (i, node) in nodes.iter().enumerate() {
            let program = self.program(request, node.program as usize)?;
            let resolved: BTreeSet<Digest> = node
                .children
                .iter()
                .map(|child| match *child {
                    ChildRef::Node(j) => outcomes[j as usize].claim_digest,
                    ChildRef::Peer(j) => peer_claims[j as usize],
                })
                .collect();
            let remaining = self.limits.max_user_cycles_total.saturating_sub(spent);
            let segments = self
                .limits
                .max_segments_total
                .saturating_sub(spent_segments);
            if remaining == 0 || segments == 0 {
                return Err(ExecError::Budget { node: i });
            }
            let bounds = Bounds {
                user_cycles: self
                    .limits
                    .max_user_cycles_per_node
                    .min(node.max_user_cycles.unwrap_or(u64::MAX))
                    .min(remaining),
                segments: self.limits.max_segments_per_node.min(segments),
                segment_po2: self.limits.segment_po2,
                capture_bytes: self.limits.max_output_capture,
                data_bytes: node.max_data_bytes,
            };
            let input = NodeInput {
                stdin: &node.stdin,
                args: &node.args,
                env: &node.env,
            };
            let observed = self
                .adapter
                .execute(&program, &input, &resolved, &bounds)
                .map_err(|error| ExecError::Execution { node: i, error })?;
            if observed.stats.user_cycles > bounds.user_cycles {
                return Err(ExecError::Overrun {
                    node: i,
                    user_cycles: observed.stats.user_cycles,
                    limit: bounds.user_cycles,
                });
            }
            spent = spent.saturating_add(observed.stats.user_cycles);
            spent_segments = spent_segments.saturating_add(observed.stats.segments);
            let checked = check(&observed, program.image_id, &resolved)
                .map_err(|error| ExecError::Check { node: i, error })?;
            let node_journal = observed
                .output
                .map(RecordedOutput::into_journal)
                .unwrap_or_default();
            outcomes.push(NodeOutcome {
                claim_digest: checked.claim_digest,
                image_id: program.image_id,
                journal_len: node_journal.len(),
                stats: observed.stats,
                assumptions_recorded: observed.recorded.len(),
                assumptions_closed: checked.closed,
                stdout: observed.stdout,
                stderr: observed.stderr,
            });
            // The answer carries the root's journal alone. A child's claim stands for it from
            // here on, so its journal is dropped in this iteration, before the next node runs.
            if i + 1 == nodes.len() {
                journal = node_journal;
            }
        }
        let root = outcomes.last().expect("validated: at least one node");
        Ok(Resolved {
            claim_digest: root.claim_digest,
            image_id: root.image_id,
            journal,
            nodes: outcomes,
        })
    }
}

fn report(code: ErrorCode, node: Option<usize>, message: impl fmt::Display) -> ErrorReport {
    ErrorReport::new(
        code,
        node.and_then(|node| u32::try_from(node).ok()),
        &message.to_string(),
    )
}

fn exec_report(error: &ExecError) -> ErrorReport {
    let code = match error {
        ExecError::PeerClaims { .. } => ErrorCode::Internal,
        ExecError::Program { .. } => ErrorCode::Program,
        ExecError::Budget { .. } | ExecError::Overrun { .. } | ExecError::Execution { .. } => {
            ErrorCode::Execution
        }
        ExecError::Check { .. } => ErrorCode::Claim,
    };
    report(code, error.node(), error)
}

/// The enclave runtime's engine for RISC Zero: the inherent methods above, with their errors as
/// the protocol reports them, and the answer from the root's claim and the nodes' reports.
impl<A: Adapter> zkvm_tee_protocol::Engine for Engine<A> {
    type Zkvm = Risc0;
    type Validated<'r> = Validated<'r>;
    type Resolved = Resolved;

    /// The executor reads several `RISC0_*` variables.
    fn environment_prefixes(&self) -> &[&str] {
        &["RISC0_"]
    }

    fn validate<'r>(&self, request: &'r AttestRequest) -> Result<Validated<'r>, ErrorReport> {
        validate(request, &self.limits).map_err(|error| report(ErrorCode::Request, None, error))
    }

    fn resolve(
        &self,
        request: &Validated<'_>,
        peer_claims: &[Digest],
    ) -> Result<Resolved, ErrorReport> {
        // The inherent method, which takes precedence over this one.
        Engine::<A>::resolve(self, request, peer_claims).map_err(|error| exec_report(&error))
    }

    fn claim_digest(resolved: &Resolved) -> Digest {
        resolved.claim_digest
    }

    fn attested(
        resolved: Resolved,
        receipt: TeeReceipt,
        claim_document: Option<Evidence>,
    ) -> Attested {
        let nodes = resolved
            .nodes
            .into_iter()
            .map(|node| NodeReport {
                claim_digest: node.claim_digest,
                image_id: node.image_id,
                journal_len: node.journal_len as u64,
                user_cycles: node.stats.user_cycles,
                total_cycles: node.stats.total_cycles,
                segments: node.stats.segments,
                assumptions_recorded: u32::try_from(node.assumptions_recorded).unwrap_or(u32::MAX),
                assumptions_closed: u32::try_from(node.assumptions_closed).unwrap_or(u32::MAX),
                elapsed_us: u64::try_from(node.stats.elapsed.as_micros()).unwrap_or(u64::MAX),
                stdout: node.stdout,
                stderr: node.stderr,
            })
            .collect();
        Attested {
            receipt,
            image_id: resolved.image_id,
            journal: resolved.journal,
            claim_document,
            nodes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapter::{Assumption, ExitCode, Observed, Recorded, SessionClaim};
    use zkvm_tee_protocol::{PeerClaim, Program as Blob};
    use zkvm_tee_risc0::{Node, journal_digest, ok_claim_digest};
    use zkvm_tee_types::{PeerTimes, PlatformKind};

    const OUTPUT: Digest = Digest::from_bytes([0xee; 32]);
    const PEER: Digest = Digest::from_bytes([0xaa; 32]);

    /// One execution as the test adapter saw it.
    #[derive(Debug)]
    struct Call {
        image_id: Digest,
        resolved: BTreeSet<Digest>,
        bounds: Bounds,
    }

    /// A test adapter. A program's image ID is its first byte, repeated. An execution journals
    /// its stdin, assumes every claim it may, as the executor records it, and spends `cycles`
    /// user cycles in one segment.
    struct Scripted {
        cycles: u64,
        loads: Mutex<usize>,
        calls: Mutex<Vec<Call>>,
    }

    impl Scripted {
        fn new(cycles: u64) -> Self {
            Self {
                cycles,
                loads: Mutex::new(0),
                calls: Mutex::new(Vec::new()),
            }
        }
    }

    impl Adapter for Scripted {
        fn load(&self, blob: &[u8], max_image_bytes: u64) -> Result<Program, ProgramError> {
            let bytes = blob.len() as u64;
            if bytes > max_image_bytes {
                return Err(ProgramError::ImageSize {
                    bytes,
                    max: max_image_bytes,
                });
            }
            *self.loads.lock().unwrap() += 1;
            Ok(Program {
                binary: blob.to_vec(),
                image_id: Digest::from_bytes([blob[0]; 32]),
            })
        }

        fn execute(
            &self,
            program: &Program,
            input: &NodeInput<'_>,
            resolved: &BTreeSet<Digest>,
            bounds: &Bounds,
        ) -> Result<Observed, BackendError> {
            self.calls.lock().unwrap().push(Call {
                image_id: program.image_id,
                resolved: resolved.clone(),
                bounds: *bounds,
            });
            let assumed: Vec<Assumption> = resolved
                .iter()
                .map(|claim| Assumption {
                    claim: *claim,
                    control_root: Digest::ZERO,
                })
                .collect();
            Ok(Observed {
                exit_code: ExitCode::Halted(0),
                pre_state: program.image_id,
                input: Digest::ZERO,
                output: Some(RecordedOutput::new(input.stdin.to_vec(), |_| OUTPUT)),
                recorded: assumed
                    .iter()
                    .map(|assumption| Recorded {
                        declared: *assumption,
                        matched: Some(*assumption),
                    })
                    .collect(),
                session: Ok(SessionClaim {
                    assumptions: assumed.into_iter().map(Some).collect(),
                    unconditional: ok_claim_digest(program.image_id, journal_digest(input.stdin)),
                }),
                committed_output: Some(OUTPUT),
                stats: Stats {
                    user_cycles: self.cycles,
                    segments: 1,
                    ..Stats::default()
                },
                stdout: Vec::new(),
                stderr: Vec::new(),
            })
        }
    }

    fn node(program: u32, stdin: &[u8], children: Vec<ChildRef>) -> Node {
        Node {
            program,
            stdin: stdin.to_vec(),
            children,
            ..Node::default()
        }
    }

    fn peer() -> PeerClaim {
        PeerClaim {
            document: Evidence {
                kind: PlatformKind::Nitro,
                document: vec![0xaa; 3],
            },
            claim_digest: PEER,
            peers: PeerTimes::NONE,
        }
    }

    /// `root(program 2) ⊢ [leaf(program 1), peer 0]`.
    fn composed() -> AttestRequest {
        AttestRequest {
            programs: vec![Blob(vec![1]), Blob(vec![2])],
            peers: vec![peer()],
            nodes: vec![
                node(0, b"leaf", vec![]),
                node(1, b"root", vec![ChildRef::Node(0), ChildRef::Peer(0)]),
            ],
            claim_document: false,
        }
    }

    /// A chain of `length` nodes of program 1.
    fn chain(length: u32) -> AttestRequest {
        AttestRequest {
            programs: vec![Blob(vec![1])],
            peers: vec![],
            nodes: (0..length)
                .map(|i| {
                    let children = i.checked_sub(1).map(ChildRef::Node).into_iter().collect();
                    node(0, b"link", children)
                })
                .collect(),
            claim_document: false,
        }
    }

    fn resolve(
        engine: &Engine<Scripted>,
        request: &AttestRequest,
        peer_claims: &[Digest],
    ) -> Result<Resolved, ExecError> {
        engine.resolve(&engine.validate(request).unwrap(), peer_claims)
    }

    #[test]
    fn child_and_peer_claims_resolve_node_assumptions() {
        let engine = Engine::new(Scripted::new(1), Limits::default());
        let resolved = resolve(&engine, &composed(), &[PEER]).unwrap();
        let leaf = ok_claim_digest(Digest::from_bytes([1; 32]), journal_digest(b"leaf"));
        let root = Digest::from_bytes([2; 32]);
        assert_eq!(
            resolved.claim_digest,
            ok_claim_digest(root, journal_digest(b"root"))
        );
        assert_eq!(resolved.image_id, root);
        assert_eq!(resolved.journal, b"root");
        let calls = engine.adapter.calls.lock().unwrap();
        assert_eq!(calls[0].resolved, BTreeSet::new());
        assert_eq!(calls[1].image_id, root);
        assert_eq!(calls[1].resolved, BTreeSet::from([leaf, PEER]));
        assert_eq!(resolved.nodes[0].claim_digest, leaf);
        assert_eq!(resolved.nodes[1].assumptions_closed, 2);

        assert_eq!(
            resolve(&engine, &composed(), &[]).unwrap_err(),
            ExecError::PeerClaims {
                expected: 1,
                actual: 0
            }
        );
    }

    #[test]
    fn program_loading_reuses_cache_and_enforces_image_size_limit() {
        let engine = Engine::new(Scripted::new(1), Limits::default());
        resolve(&engine, &chain(3), &[]).unwrap();
        assert_eq!(*engine.adapter.loads.lock().unwrap(), 1);

        let bounded = Engine::new(
            Scripted::new(1),
            Limits {
                max_image_bytes: 0,
                ..Limits::default()
            },
        );
        assert_eq!(
            resolve(&bounded, &chain(1), &[]).unwrap_err(),
            ExecError::Program {
                program: 0,
                error: ProgramError::ImageSize { bytes: 1, max: 0 }
            }
        );
        assert!(bounded.adapter.calls.lock().unwrap().is_empty());
    }

    #[test]
    fn each_node_gets_what_remains_of_the_request_budget() {
        let limits = Limits {
            max_user_cycles_per_node: 100,
            max_user_cycles_total: 150,
            max_segments_per_node: 5,
            max_segments_total: 6,
            ..Limits::default()
        };
        // 60 cycles a node: the third is bounded by the 30 left, and overruns them.
        let engine = Engine::new(Scripted::new(60), limits.clone());
        assert_eq!(
            resolve(&engine, &chain(3), &[]).unwrap_err(),
            ExecError::Overrun {
                node: 2,
                user_cycles: 60,
                limit: 30
            }
        );
        let calls = engine.adapter.calls.lock().unwrap();
        let bounds: Vec<(u64, u64)> = calls
            .iter()
            .map(|call| (call.bounds.user_cycles, call.bounds.segments))
            .collect();
        assert_eq!(bounds, [(100, 5), (90, 5), (30, 4)]);

        // A node's own limit lowers the enclave's.
        let mut request = chain(1);
        request.nodes[0].max_user_cycles = Some(10);
        let engine = Engine::new(Scripted::new(1), limits.clone());
        resolve(&engine, &request, &[]).unwrap();
        assert_eq!(
            engine.adapter.calls.lock().unwrap()[0].bounds.user_cycles,
            10
        );

        // Spent budgets stop the request before the next node runs.
        let spent = Engine::new(
            Scripted::new(75),
            Limits {
                max_user_cycles_per_node: 75,
                ..limits.clone()
            },
        );
        assert_eq!(
            resolve(&spent, &chain(3), &[]).unwrap_err(),
            ExecError::Budget { node: 2 }
        );
        assert_eq!(spent.adapter.calls.lock().unwrap().len(), 2);
        let segments = Engine::new(
            Scripted::new(1),
            Limits {
                max_segments_total: 2,
                ..limits
            },
        );
        assert_eq!(
            resolve(&segments, &chain(3), &[]).unwrap_err(),
            ExecError::Budget { node: 2 }
        );
    }
}
