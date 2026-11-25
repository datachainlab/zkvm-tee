//! Structural checks of an attest request, before anything is loaded or executed.
use crate::Limits;
pub use zkvm_tee_exec_commons::RequestError;
use zkvm_tee_exec_commons::validation::{self, count, index, size};
use zkvm_tee_protocol::ChildRef;
use zkvm_tee_sp1::AttestRequest;

/// A request that passed [`validate`], with the SHA-256 of each program.
#[derive(Clone, Debug)]
pub struct Validated<'r> {
    request: &'r AttestRequest,
    program_digests: Vec<[u8; 32]>,
}

impl<'r> Validated<'r> {
    #[must_use]
    pub const fn request(&self) -> &'r AttestRequest {
        self.request
    }

    #[must_use]
    pub fn program_digest(&self, index: usize) -> [u8; 32] {
        self.program_digests[index]
    }
}

/// Check counts, sizes, indices, topological order, duplicate programs and peers, and that the
/// root uses every entry. Indices are in range afterwards, so later stages can index without
/// checks.
/// # Errors
/// The first rule the request breaks.
pub fn validate<'r>(
    request: &'r AttestRequest,
    limits: &Limits,
) -> Result<Validated<'r>, RequestError> {
    let program_digests = entries(request, limits)?;
    nodes(request, limits)?;
    validation::reach(
        request
            .nodes
            .iter()
            .map(|node| (node.program, node.children.as_slice())),
        request.programs.len(),
        request.peers.len(),
    )?;
    Ok(Validated {
        request,
        program_digests,
    })
}

/// Programs and peers' claims: counts, sizes, duplicates. Returns program digests.
fn entries(request: &AttestRequest, limits: &Limits) -> Result<Vec<[u8; 32]>, RequestError> {
    count("nodes", request.nodes.len(), 1, limits.max_nodes)?;
    count("programs", request.programs.len(), 1, limits.max_programs)?;
    count("peers", request.peers.len(), 0, limits.max_peers)?;
    count(
        "peer statements",
        request.peer_statements.len(),
        request.peers.len(),
        request.peers.len(),
    )?;

    let program_digests = validation::programs(&request.programs, limits.max_program_bytes)?;
    validation::peers(&request.peers, limits.max_evidence_bytes)?;
    Ok(program_digests)
}

/// Each node: program, inputs, children (earlier nodes or existing peers, in order and as often
/// as the program verifies them).
fn nodes(request: &AttestRequest, limits: &Limits) -> Result<(), RequestError> {
    for (i, node) in request.nodes.iter().enumerate() {
        index("program", i, node.program, request.programs.len())?;
        count(
            "stdin buffers",
            node.stdin.len(),
            0,
            limits.max_stdin_buffers,
        )?;
        let stdin_bytes = node.stdin.iter().map(|buffer| buffer.len()).sum::<usize>();
        size("stdin of node", i, stdin_bytes, limits.max_stdin_bytes)?;
        count("children", node.children.len(), 0, limits.max_children)?;
        for child in &node.children {
            match *child {
                ChildRef::Node(j) => {
                    index("earlier node", i, j, i)?;
                }
                ChildRef::Peer(j) => {
                    index("peer claim", i, j, request.peers.len())?;
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_bytes::ByteBuf;
    use zkvm_tee_protocol::{PeerClaim, Program};
    use zkvm_tee_sp1::{Node, ProgramVKey, Statement};
    use zkvm_tee_types::{Digest, Evidence, PeerTimes, PlatformKind};

    fn node(program: u32, children: Vec<ChildRef>) -> Node {
        Node {
            program,
            children,
            ..Node::default()
        }
    }

    fn peer(byte: u8) -> PeerClaim {
        PeerClaim {
            document: Evidence {
                kind: PlatformKind::Nitro,
                document: vec![byte; 3],
            },
            claim_digest: Digest::from([byte; 32]),
            peers: PeerTimes::NONE,
        }
    }

    fn statement(byte: u8) -> Statement {
        Statement {
            program_vkey: ProgramVKey([0; 32]),
            public_values_digest: Digest::from([byte; 32]),
        }
    }

    /// `root(p1) ⊢ [mid(p0) ⊢ [leaf(p0), peer 0, leaf(p0)], peer 1]`.
    fn request() -> AttestRequest {
        AttestRequest {
            programs: vec![Program(vec![0]), Program(vec![1])],
            peers: vec![peer(3), peer(4)],
            peer_statements: vec![statement(3), statement(4)],
            nodes: vec![
                node(0, vec![]),
                node(
                    0,
                    vec![ChildRef::Node(0), ChildRef::Peer(0), ChildRef::Node(0)],
                ),
                node(1, vec![ChildRef::Node(1), ChildRef::Peer(1)]),
            ],
            claim_document: false,
        }
    }

    fn rejects(request: &AttestRequest, expected: &RequestError) {
        assert_eq!(
            validate(request, &Limits::default()).unwrap_err(),
            *expected
        );
    }

    #[test]
    fn accepts_a_dag_that_uses_everything_with_repeated_children() {
        let request = request();
        let validated = validate(&request, &Limits::default()).unwrap();
        assert_eq!(validated.request(), &request);
    }

    #[test]
    fn checks_program_and_peer_entries_with_their_own_limits() {
        let limits = Limits {
            max_program_bytes: 8,
            max_evidence_bytes: 3,
            ..Limits::default()
        };
        let base = request();
        validate(&base, &limits).unwrap();

        let mut duplicate_program = base.clone();
        duplicate_program.programs[1] = duplicate_program.programs[0].clone();
        let mut duplicate_document = base.clone();
        duplicate_document.peers[1].document = duplicate_document.peers[0].document.clone();

        for (request, max_evidence_bytes, expected) in [
            (
                duplicate_program,
                3,
                RequestError::Duplicate {
                    what: "program",
                    index: 1,
                },
            ),
            (
                duplicate_document,
                3,
                RequestError::Duplicate {
                    what: "peer claim document",
                    index: 1,
                },
            ),
            (
                base,
                2,
                RequestError::Size {
                    what: "peer claim document",
                    index: 0,
                    len: 3,
                    max: 2,
                },
            ),
        ] {
            assert_eq!(
                validate(
                    &request,
                    &Limits {
                        max_evidence_bytes,
                        ..limits.clone()
                    },
                )
                .unwrap_err(),
                expected
            );
        }
    }

    #[test]
    fn checks_references_peer_statements_and_reachability() {
        let mut forward = request();
        forward.nodes[1].children.push(ChildRef::Node(1));
        rejects(
            &forward,
            &RequestError::Index {
                what: "earlier node",
                at: 1,
                index: 1,
            },
        );

        let mut statements = request();
        statements.peer_statements.pop();
        // The statement count is checked before even malformed program entries.
        statements.programs[1] = statements.programs[0].clone();
        rejects(
            &statements,
            &RequestError::Count {
                what: "peer statements",
                count: 1,
                min: 2,
                max: 2,
            },
        );

        let mut unused = request();
        unused.nodes[2]
            .children
            .retain(|child| *child != ChildRef::Peer(1));
        rejects(
            &unused,
            &RequestError::Unused {
                what: "peer claim",
                index: 1,
            },
        );
    }

    #[test]
    fn bounds_inputs() {
        let limits = Limits {
            max_nodes: 3,
            max_stdin_buffers: 1,
            max_stdin_bytes: 4,
            ..Limits::default()
        };
        let mut buffers = request();
        buffers.nodes[0].stdin = vec![ByteBuf::from(vec![1]), ByteBuf::from(vec![2])];
        assert!(matches!(
            validate(&buffers, &limits),
            Err(RequestError::Count {
                what: "stdin buffers",
                ..
            })
        ));
        let mut bytes = request();
        bytes.nodes[0].stdin = vec![ByteBuf::from(vec![0; 5])];
        assert!(matches!(
            validate(&bytes, &limits),
            Err(RequestError::Size { .. })
        ));
        let mut nodes = request();
        nodes.nodes.push(node(0, Vec::new()));
        assert!(matches!(
            validate(&nodes, &limits),
            Err(RequestError::Count {
                what: "nodes",
                count: 4,
                max: 3,
                ..
            })
        ));
    }
}
