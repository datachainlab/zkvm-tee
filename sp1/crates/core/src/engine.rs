//! Resolution of a request DAG.
use crate::{
    Limits,
    adapter::Adapter,
    check::{CheckError, ChildClaim, check},
    observation::{BackendError, Bounds, NodeInput, Stats},
    program::{Program, ProgramError},
    validate::{RequestError, Validated, validate},
};
use std::{
    fmt,
    sync::{Arc, Mutex, PoisonError},
};
use zkvm_tee_exec_commons::ProgramCache;
use zkvm_tee_protocol::{ChildRef, ErrorCode, ErrorReport};
use zkvm_tee_sp1::{AttestRequest, Attested, NodeReport, Sp1, Statement};
use zkvm_tee_types::{Digest, Evidence, TeeReceipt};

/// One executed node.
#[derive(Clone, Debug)]
pub struct NodeOutcome {
    pub claim_digest: Digest,
    pub statement: Statement,
    pub public_values_len: usize,
    pub verified: usize,
    pub vkey_cached: bool,
    pub stats: Stats,
    pub stdout: String,
    pub stderr: String,
}

/// The root's claim, after every node passed [`check`](crate::check).
#[derive(Clone, Debug)]
pub struct Resolved {
    pub claim_digest: Digest,
    pub statement: Statement,
    pub public_values: Vec<u8>,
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
    /// A peer's statement does not give the claim its document attests.
    PeerStatement {
        peer: usize,
    },
    /// A peer's statement names a key that is not a packed verifying key.
    PeerKey {
        peer: usize,
    },
    Program {
        program: usize,
        error: ProgramError,
    },
    /// The node has no instruction allowance or the request's constrained cycle budget is spent.
    Budget {
        node: usize,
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
            Self::Budget { node } | Self::Execution { node, .. } | Self::Check { node, .. } => {
                Some(*node)
            }
            Self::PeerClaims { .. }
            | Self::PeerStatement { .. }
            | Self::PeerKey { .. }
            | Self::Program { .. } => None,
        }
    }
}

impl fmt::Display for ExecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PeerClaims { expected, actual } => {
                write!(f, "{actual} peer claims for {expected} peers")
            }
            Self::PeerStatement { peer } => {
                write!(
                    f,
                    "peer {peer}: the statement does not give the attested claim"
                )
            }
            Self::PeerKey { peer } => {
                write!(f, "peer {peer}: the statement's key is not a verifying key")
            }
            Self::Program { program, error } => write!(f, "program {program}: {error}"),
            Self::Budget { node } => write!(
                f,
                "node {node}: no instructions allowed by the execution budget"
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
    /// Held while a program loads: one verifying-key derivation at a time.
    loading: Mutex<()>,
    cache: Mutex<ProgramCache<Program>>,
}

impl<A: Adapter> Engine<A> {
    #[must_use]
    pub fn new(adapter: A, limits: Limits) -> Self {
        let cache = Mutex::new(ProgramCache::new(limits.max_cached_programs));
        Self {
            adapter,
            limits,
            loading: Mutex::new(()),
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

    /// Load a request program and derive its verifying key, from the cache when the same ELF
    /// was loaded before. Returns whether it was cached.
    /// # Errors
    /// See [`Adapter::vk_words`] and [`Program::new`].
    pub fn program(
        &self,
        request: &Validated<'_>,
        index: usize,
    ) -> Result<(Arc<Program>, bool), ExecError> {
        if let Some(program) = self.cached(request, index) {
            return Ok((program, true));
        }
        self.load_in_turn(request, index)
    }

    fn cached(&self, request: &Validated<'_>, index: usize) -> Option<Arc<Program>> {
        // Read before the lock: an index out of range panics without poisoning the cache.
        let digest = request.program_digest(index);
        let cache = self.cache.lock().unwrap_or_else(PoisonError::into_inner);
        cache.get(&digest)
    }

    /// Load a program that the cache did not hold when it was asked for. Loads run one at a
    /// time, and the cache is consulted again once it is this one's turn: a derivation takes
    /// every core, and requests for the same new program would otherwise each derive its key.
    fn load_in_turn(
        &self,
        request: &Validated<'_>,
        index: usize,
    ) -> Result<(Arc<Program>, bool), ExecError> {
        let _loading = self.loading.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(program) = self.cached(request, index) {
            return Ok((program, true));
        }
        let elf = &request.request().programs[index].0;
        let program = self
            .adapter
            .vk_words(elf, self.limits.max_image_bytes)
            .and_then(|vk_words| Program::new(elf, vk_words))
            .map(Arc::new)
            .map_err(|error| ExecError::Program {
                program: index,
                error,
            })?;
        let digest = request.program_digest(index);
        self.cache
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(digest, Arc::clone(&program));
        Ok((program, false))
    }

    /// The peers' claims as children: each peer's statement, if it gives the claim the enclave
    /// admitted from that peer's document. `peer_claims` are those claims, in request order.
    fn peer_children(
        request: &Validated<'_>,
        peer_claims: &[Digest],
    ) -> Result<Vec<ChildClaim>, ExecError> {
        let statements = &request.request().peer_statements;
        if peer_claims.len() != statements.len() {
            return Err(ExecError::PeerClaims {
                expected: statements.len(),
                actual: peer_claims.len(),
            });
        }
        statements
            .iter()
            .zip(peer_claims)
            .enumerate()
            .map(|(peer, (statement, claim))| {
                if statement.claim_digest() != *claim {
                    return Err(ExecError::PeerStatement { peer });
                }
                ChildClaim::of(statement).ok_or(ExecError::PeerKey { peer })
            })
            .collect()
    }

    /// Execute every node in request order and check it. A node's deferred-proofs digest may
    /// chain only the claims of its children, in their order: earlier nodes, already checked,
    /// and peers' claims, which `peer_claims` gives in request order. The caller must have
    /// admitted them from their claim documents.
    /// # Errors
    /// The first node that fails, a program that does not load, or a peer whose statement
    /// does not give its claim.
    /// # Panics
    /// Never: validation proved every index in range and the request non-empty.
    pub fn resolve(
        &self,
        request: &Validated<'_>,
        peer_claims: &[Digest],
    ) -> Result<Resolved, ExecError> {
        let peers = Self::peer_children(request, peer_claims)?;
        let nodes = &request.request().nodes;
        let mut claims: Vec<ChildClaim> = Vec::with_capacity(nodes.len());
        let mut outcomes = Vec::with_capacity(nodes.len());
        let mut spent_cycles = 0_u64;
        let mut public_values = Vec::new();
        for (i, node) in nodes.iter().enumerate() {
            let (program, vkey_cached) = self.program(request, node.program as usize)?;
            let children: Vec<ChildClaim> = node
                .children
                .iter()
                .map(|child| match *child {
                    ChildRef::Node(j) => claims[j as usize],
                    ChildRef::Peer(j) => peers[j as usize],
                })
                .collect();
            let remaining_cycles = self.limits.max_cycles_total.saturating_sub(spent_cycles);
            // Unconstrained instructions consume the node's allowance, but not SP1's global
            // clock. Capping all instructions by the remainder also bounds constrained cycles.
            let instruction_limit = self
                .limits
                .max_instructions_per_node
                .min(node.max_cycles.unwrap_or(u64::MAX))
                .min(remaining_cycles);
            if instruction_limit == 0 {
                return Err(ExecError::Budget { node: i });
            }
            let bounds = Bounds {
                image_bytes: self.limits.max_image_bytes,
                instructions: instruction_limit,
                memory_bytes: self.limits.max_memory_bytes,
                public_values_bytes: self.limits.max_public_values_bytes,
                data_bytes: node.max_data_bytes,
            };
            let observation = self
                .adapter
                .execute(&program, &NodeInput { stdin: &node.stdin }, &bounds)
                .map_err(|error| ExecError::Execution { node: i, error })?;
            spent_cycles = spent_cycles.saturating_add(observation.stats.cycles);
            let step = |digest, vk_words, public_values_digest| {
                self.adapter
                    .deferred_step(digest, vk_words, public_values_digest)
            };
            let checked = check(&observation, &program, &children, step)
                .map_err(|error| ExecError::Check { node: i, error })?;
            claims.push(checked.child);
            outcomes.push(NodeOutcome {
                claim_digest: checked.claim_digest,
                statement: checked.statement,
                public_values_len: observation.public_values.len(),
                verified: checked.verified,
                vkey_cached,
                stats: observation.stats,
                stdout: observation.stdout,
                stderr: observation.stderr,
            });
            // The answer carries the root's public values alone. A child's claim stands for
            // them from here on, so they are dropped in this iteration, before the next node runs.
            if i + 1 == nodes.len() {
                public_values = observation.public_values;
            }
        }
        let root = outcomes.last().expect("validated: at least one node");
        Ok(Resolved {
            claim_digest: root.claim_digest,
            statement: root.statement,
            public_values,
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
        ExecError::PeerStatement { .. } | ExecError::PeerKey { .. } => ErrorCode::Request,
        ExecError::PeerClaims { .. } => ErrorCode::Internal,
        ExecError::Program { .. } => ErrorCode::Program,
        ExecError::Budget { .. } | ExecError::Execution { .. } => ErrorCode::Execution,
        ExecError::Check { .. } => ErrorCode::Claim,
    };
    report(code, error.node(), error)
}

/// The enclave runtime's engine for SP1: the inherent methods above, with their errors as the
/// protocol reports them, and the answer from the root's claim and the nodes' reports.
impl<A: Adapter> zkvm_tee_protocol::Engine for Engine<A> {
    type Zkvm = Sp1;
    type Validated<'r> = Validated<'r>;
    type Resolved = Resolved;

    /// Variables that SP1's executor, machine and setup read: tuning of the prover's shapes and
    /// traces, profiling, and `DUMP_ELF_OUTPUT`, with which the `DUMP_ELF` syscall writes a file.
    fn environment_prefixes(&self) -> &[&str] {
        &[
            "SP1_",
            "DUMP_ELF_OUTPUT",
            "ELEMENT_THRESHOLD",
            "FULL_SIZE_SHARDS",
            "GAS_TRACE_CHUNK_",
            "HEIGHT_THRESHOLD",
            "MEMORY_LIMIT",
            "MINIMAL_TRACE_CHUNK_THRESHOLD",
            "RUST_LOGGER",
            "SHARD_SIZE",
            "TRACE_",
        ]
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
                program_vkey: node.statement.program_vkey,
                public_values_len: node.public_values_len as u64,
                cycles: node.stats.cycles,
                verified: u32::try_from(node.verified).unwrap_or(u32::MAX),
                vkey_cached: node.vkey_cached,
                elapsed_us: u64::try_from(node.stats.elapsed.as_micros()).unwrap_or(u64::MAX),
                stdout: node.stdout.into_bytes(),
                stderr: node.stderr.into_bytes(),
            })
            .collect();
        Attested {
            receipt,
            program_vkey: resolved.statement.program_vkey,
            public_values: resolved.public_values,
            claim_document,
            nodes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        check::deferred_chain,
        observation::{Commitments, Observation},
        testing::{le_words, step},
    };
    use serde_bytes::ByteBuf;
    use sha2::{Digest as _, Sha256};
    use std::{
        panic::{self, AssertUnwindSafe},
        sync::{TryLockError, mpsc},
        thread,
        time::Duration,
    };
    use zkvm_tee_protocol::{PeerClaim, Program as Elf};
    use zkvm_tee_sp1::{KOALABEAR_PRIME, Node, ProgramVKey, public_values_digest};
    use zkvm_tee_types::{PeerTimes, PlatformKind};

    /// How long a test waits for another thread before it gives up.
    const PATIENCE: Duration = Duration::from_secs(30);

    /// Holds a load until the test lets it finish.
    struct Gate {
        /// Told when the load has begun.
        begun: mpsc::Sender<()>,
        /// Waited for before the load returns.
        finish: mpsc::Receiver<()>,
    }

    /// A test adapter. A program's verifying key has its first byte as every word, but for the
    /// byte 255, which stands for a release that derives a word outside the field. An execution
    /// commits its first input buffer as its public values, and the deferred-proofs digest that
    /// its second buffer holds, and spends `cycles` cycles.
    struct Scripted {
        cycles: u64,
        loads: Mutex<usize>,
        /// Holds the first load.
        gate: Mutex<Option<Gate>>,
        bounds: Mutex<Vec<Bounds>>,
        /// The key words of each child that a step took, in order.
        steps: Mutex<Vec<[u32; 8]>>,
    }

    impl Scripted {
        fn new(cycles: u64) -> Self {
            Self {
                cycles,
                loads: Mutex::new(0),
                gate: Mutex::new(None),
                bounds: Mutex::new(Vec::new()),
                steps: Mutex::new(Vec::new()),
            }
        }
    }

    impl Adapter for Scripted {
        fn vk_words(&self, elf: &[u8], max_image_bytes: u64) -> Result<[u32; 8], ProgramError> {
            let bytes = elf.len() as u64;
            if bytes > max_image_bytes {
                return Err(ProgramError::ImageSize {
                    bytes,
                    max: max_image_bytes,
                });
            }
            *self.loads.lock().unwrap() += 1;
            let gate = self.gate.lock().unwrap().take();
            if let Some(gate) = gate {
                gate.begun.send(()).unwrap();
                gate.finish.recv_timeout(PATIENCE).unwrap();
            }
            Ok([match elf[0] {
                u8::MAX => KOALABEAR_PRIME,
                byte => u32::from(byte),
            }; 8])
        }

        fn execute(
            &self,
            _program: &Program,
            input: &NodeInput<'_>,
            bounds: &Bounds,
        ) -> Result<Observation, BackendError> {
            self.bounds.lock().unwrap().push(*bounds);
            let public_values = input.stdin[0].to_vec();
            let digest_words = le_words(Sha256::digest(&public_values).into());
            let deferred = le_words(input.stdin[1].as_slice().try_into().unwrap());
            let mut commitments = Commitments::default();
            for (index, (public, deferred)) in (0..).zip(digest_words.iter().zip(&deferred)) {
                commitments.public_values.record(index, u64::from(*public));
                commitments
                    .deferred_proofs
                    .record(index, u64::from(*deferred));
            }
            Ok(Observation {
                exit_code: 0,
                public_values,
                digest_words,
                commitments,
                stats: Stats {
                    cycles: self.cycles,
                    ..Stats::default()
                },
                stdout: String::new(),
                stderr: String::new(),
            })
        }

        fn deferred_step(
            &self,
            digest: [u32; 8],
            vk_words: [u32; 8],
            public_values_digest: [u8; 32],
        ) -> [u32; 8] {
            self.steps.lock().unwrap().push(vk_words);
            step(digest, vk_words, public_values_digest)
        }
    }

    /// A node of `program` that commits `public_values` and the chain of `verified`.
    fn node(
        program: u32,
        public_values: &[u8],
        verified: &[ChildClaim],
        children: Vec<ChildRef>,
    ) -> Node {
        let deferred = deferred_chain(verified, step);
        let deferred: Vec<u8> = deferred
            .iter()
            .flat_map(|word| word.to_le_bytes())
            .collect();
        Node {
            program,
            stdin: vec![ByteBuf::from(public_values), ByteBuf::from(deferred)],
            children,
            max_cycles: None,
            max_data_bytes: None,
        }
    }

    fn claim(key: u8, public_values: &[u8]) -> ChildClaim {
        ChildClaim {
            vk_words: [u32::from(key); 8],
            public_values_digest: *public_values_digest(public_values).as_bytes(),
        }
    }

    const PEER_KEY: u8 = 9;

    fn peer_statement() -> Statement {
        Statement {
            program_vkey: ProgramVKey::from_words([u32::from(PEER_KEY); 8]).unwrap(),
            public_values_digest: public_values_digest(b"peer"),
        }
    }

    fn peer() -> PeerClaim {
        PeerClaim {
            document: Evidence {
                kind: PlatformKind::Nitro,
                document: vec![PEER_KEY; 3],
            },
            claim_digest: peer_statement().claim_digest(),
            peers: PeerTimes::NONE,
        }
    }

    /// `root(program 2)` verifies the peer, `leaf(program 1)`, and the peer again.
    fn composed() -> AttestRequest {
        let (leaf, peered) = (claim(1, b"leaf"), claim(PEER_KEY, b"peer"));
        AttestRequest {
            programs: vec![Elf(vec![1]), Elf(vec![2])],
            peers: vec![peer()],
            peer_statements: vec![peer_statement()],
            nodes: vec![
                node(0, b"leaf", &[], vec![]),
                node(
                    1,
                    b"root",
                    &[peered, leaf, peered],
                    vec![ChildRef::Peer(0), ChildRef::Node(0), ChildRef::Peer(0)],
                ),
            ],
            claim_document: false,
        }
    }

    /// A chain of `length` nodes of program 1, each verifying the one before.
    fn chain(length: u8) -> AttestRequest {
        AttestRequest {
            programs: vec![Elf(vec![1])],
            peers: vec![],
            peer_statements: vec![],
            nodes: (0..length)
                .map(|i| {
                    let (verified, children) = match i.checked_sub(1) {
                        Some(previous) => (
                            vec![claim(1, &[previous])],
                            vec![ChildRef::Node(previous.into())],
                        ),
                        None => (vec![], vec![]),
                    };
                    node(0, &[i], &verified, children)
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
    fn engine_preserves_child_order_and_repetitions_in_deferred_chain() {
        let engine = Engine::new(Scripted::new(1), Limits::default());
        let peer = peer().claim_digest;
        let resolved = resolve(&engine, &composed(), &[peer]).unwrap();
        assert_eq!(
            resolved.statement.program_vkey,
            ProgramVKey::from_words([2; 8]).unwrap()
        );
        assert_eq!(resolved.public_values, b"root");
        assert_eq!(resolved.nodes[1].verified, 3);
        assert_eq!(
            *engine.adapter.steps.lock().unwrap(),
            [[u32::from(PEER_KEY); 8], [1; 8], [u32::from(PEER_KEY); 8]]
        );

        // In another order, the chain is not the one the program committed.
        let mut reordered = composed();
        reordered.nodes[1].children.swap(0, 1);
        assert!(matches!(
            resolve(&engine, &reordered, &[peer]),
            Err(ExecError::Check {
                node: 1,
                error: CheckError::Deferred { .. }
            })
        ));
    }

    #[test]
    fn peer_statement_requires_matching_claim_and_valid_key() {
        let engine = Engine::new(Scripted::new(1), Limits::default());
        let request = composed();
        assert_eq!(
            resolve(&engine, &request, &[Digest::from([7; 32])]).unwrap_err(),
            ExecError::PeerStatement { peer: 0 }
        );
        assert_eq!(
            resolve(&engine, &request, &[]).unwrap_err(),
            ExecError::PeerClaims {
                expected: 1,
                actual: 0
            }
        );
        // A statement whose key packs no verifying key.
        let mut unpacked = request.clone();
        let mut bytes = [0xff; 32];
        bytes[0] = 0;
        unpacked.peer_statements[0].program_vkey = ProgramVKey(bytes);
        let claim = unpacked.peer_statements[0].claim_digest();
        assert_eq!(
            resolve(&engine, &unpacked, &[claim]).unwrap_err(),
            ExecError::PeerKey { peer: 0 }
        );
        assert!(engine.adapter.bounds.lock().unwrap().is_empty());
    }

    #[test]
    fn program_loading_reuses_cache_and_enforces_image_size_limit() {
        let engine = Engine::new(Scripted::new(1), Limits::default());
        let resolved = resolve(&engine, &chain(3), &[]).unwrap();
        assert_eq!(*engine.adapter.loads.lock().unwrap(), 1);
        let cached: Vec<bool> = resolved.nodes.iter().map(|node| node.vkey_cached).collect();
        assert_eq!(cached, [false, true, true]);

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
    }

    #[test]
    fn invalid_vkey_words_are_rejected_before_caching() {
        let engine = Engine::new(Scripted::new(1), Limits::default());
        let mut request = chain(1);
        request.programs = vec![Elf(vec![u8::MAX])];
        let refused = ExecError::Program {
            program: 0,
            error: ProgramError::KeyWords,
        };
        // The second request derives again: the program was not kept. Nothing is executed.
        assert_eq!(resolve(&engine, &request, &[]).unwrap_err(), refused);
        assert_eq!(resolve(&engine, &request, &[]).unwrap_err(), refused);
        assert_eq!(*engine.adapter.loads.lock().unwrap(), 2);
        assert!(engine.adapter.bounds.lock().unwrap().is_empty());
    }

    #[test]
    fn invalid_program_index_leaves_cache_usable() {
        let engine = Engine::new(Scripted::new(1), Limits::default());
        let request = chain(1);
        let validated = engine.validate(&request).unwrap();
        // The request has one program: the digest of a second is read, and panics, before any
        // lock is taken.
        let outside = panic::catch_unwind(AssertUnwindSafe(|| engine.program(&validated, 1)));
        assert!(outside.is_err());
        assert!(!engine.cache.is_poisoned() && !engine.loading.is_poisoned());
        assert!(!engine.program(&validated, 0).unwrap().1);
    }

    #[test]
    fn concurrent_cache_misses_share_one_program_load() {
        let (begun, loading) = mpsc::channel();
        let (finish, finished) = mpsc::channel();
        let adapter = Scripted::new(1);
        *adapter.gate.lock().unwrap() = Some(Gate {
            begun,
            finish: finished,
        });
        let engine = Engine::new(adapter, Limits::default());
        let request = chain(1);
        let validated = engine.validate(&request).unwrap();
        let (started, in_turn, first, second) = thread::scope(|scope| {
            let first = scope.spawn(|| engine.program(&validated, 0));
            // The first request is loading the program, which the cache does not hold yet.
            let started = loading.recv_timeout(PATIENCE).is_ok();
            let in_turn = matches!(engine.loading.try_lock(), Err(TryLockError::WouldBlock));
            // A second request that missed the cache as well: it is past its first look,
            // whenever it runs.
            let second = scope.spawn(|| engine.load_in_turn(&validated, 0));
            // Whatever was seen, the first load ends, so that both requests return.
            let _ = finish.send(());
            (
                started,
                in_turn,
                first.join().unwrap(),
                second.join().unwrap(),
            )
        });
        assert!(started, "the first request loads the program");
        assert!(in_turn, "a load holds the turn");
        // When its turn came, the second found what the first had loaded.
        let (first, second) = (first.unwrap(), second.unwrap());
        assert_eq!(*engine.adapter.loads.lock().unwrap(), 1);
        assert!(Arc::ptr_eq(&first.0, &second.0));
        assert_eq!((first.1, second.1), (false, true));
    }

    #[test]
    fn each_node_gets_what_remains_of_the_request_budget() {
        let limits = Limits {
            max_instructions_per_node: 100,
            max_cycles_total: 150,
            ..Limits::default()
        };
        let engine = Engine::new(Scripted::new(60), limits.clone());
        assert_eq!(
            resolve(&engine, &chain(4), &[]).unwrap_err(),
            ExecError::Budget { node: 3 }
        );
        let instructions: Vec<u64> = engine
            .adapter
            .bounds
            .lock()
            .unwrap()
            .iter()
            .map(|bounds| bounds.instructions)
            .collect();
        // 150 cycles: 100, then the 90 and 30 that remain, then none.
        assert_eq!(instructions, [100, 90, 30]);

        // A node's own limit lowers the enclave's.
        let mut request = chain(1);
        request.nodes[0].max_cycles = Some(10);
        let engine = Engine::new(Scripted::new(1), limits);
        resolve(&engine, &request, &[]).unwrap();
        assert_eq!(engine.adapter.bounds.lock().unwrap()[0].instructions, 10);
    }
}
