//! Structural checks of an attest request, before anything is loaded or executed.
use crate::Limits;
use std::collections::BTreeSet;
pub use zkvm_tee_exec_commons::RequestError;
use zkvm_tee_exec_commons::validation::{self, count, index, size};
use zkvm_tee_protocol::ChildRef;
use zkvm_tee_risc0::AttestRequest;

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

/// Check counts, sizes, indices, topological order, duplicates and that the root uses every
/// entry. Indices are in range afterwards, so later stages can index without checks.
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

    let program_digests = validation::programs(&request.programs, limits.max_program_bytes)?;
    validation::peers(&request.peers, limits.max_evidence_bytes)?;
    Ok(program_digests)
}

/// Each node: program, inputs, children (earlier nodes or existing peers, once each).
fn nodes(request: &AttestRequest, limits: &Limits) -> Result<(), RequestError> {
    for (i, node) in request.nodes.iter().enumerate() {
        index("program", i, node.program, request.programs.len())?;
        size("stdin of node", i, node.stdin.len(), limits.max_stdin_bytes)?;
        count(
            "arguments and environment variables",
            node.args.len() + node.env.len(),
            0,
            limits.max_args,
        )?;
        let arg_bytes = node.args.iter().map(String::len).sum::<usize>()
            + node
                .env
                .iter()
                .map(|(name, value)| name.len() + value.len())
                .sum::<usize>();
        size(
            "arguments and environment of node",
            i,
            arg_bytes,
            limits.max_arg_bytes,
        )?;
        let mut names = BTreeSet::new();
        if !node.env.iter().all(|(name, _)| names.insert(name)) {
            return Err(RequestError::Duplicate {
                what: "environment variable of node",
                index: i,
            });
        }
        count("children", node.children.len(), 0, limits.max_children)?;
        let mut children = BTreeSet::new();
        for child in &node.children {
            if !children.insert(child) {
                return Err(RequestError::Duplicate {
                    what: "child of node",
                    index: i,
                });
            }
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
    use zkvm_tee_protocol::{PeerClaim, Program};
    use zkvm_tee_risc0::Node;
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

    /// `root(p1) ⊢ [mid(p0) ⊢ [leaf(p0), peer 0], peer 1]`.
    fn request() -> AttestRequest {
        AttestRequest {
            programs: vec![Program(vec![0]), Program(vec![1])],
            peers: vec![peer(3), peer(4)],
            nodes: vec![
                node(0, vec![]),
                node(0, vec![ChildRef::Node(0), ChildRef::Peer(0)]),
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
    fn accepts_a_dag_that_uses_everything() {
        let request = request();
        let validated = validate(&request, &Limits::default()).unwrap();
        assert_eq!(validated.request(), &request);
        // A child shared by two parents is allowed.
        let mut shared = request.clone();
        shared.nodes[2].children.push(ChildRef::Node(0));
        validate(&shared, &Limits::default()).unwrap();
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
    fn rejects_forward_references_duplicates_and_unused_entries() {
        let mut forward = request();
        forward.nodes[1].children[0] = ChildRef::Node(1);
        rejects(
            &forward,
            &RequestError::Index {
                what: "earlier node",
                at: 1,
                index: 1,
            },
        );
        let mut missing = request();
        missing.nodes[2].children[1] = ChildRef::Peer(2);
        rejects(
            &missing,
            &RequestError::Index {
                what: "peer claim",
                at: 2,
                index: 2,
            },
        );
        let mut twice = request();
        twice.nodes[2].children.push(ChildRef::Peer(1));
        rejects(
            &twice,
            &RequestError::Duplicate {
                what: "child of node",
                index: 2,
            },
        );
        let mut orphan = request();
        orphan.nodes.insert(0, node(0, vec![]));
        for node in &mut orphan.nodes[1..] {
            for child in &mut node.children {
                if let ChildRef::Node(j) = child {
                    *j += 1;
                }
            }
        }
        rejects(
            &orphan,
            &RequestError::Unused {
                what: "node",
                index: 0,
            },
        );
        let mut env = request();
        env.nodes[0].env = vec![("A".into(), "1".into()), ("A".into(), "2".into())];
        rejects(
            &env,
            &RequestError::Duplicate {
                what: "environment variable of node",
                index: 0,
            },
        );
    }

    #[test]
    fn enforces_limits() {
        let limits = Limits {
            max_stdin_bytes: 1,
            ..Limits::default()
        };
        let mut large = request();
        large.nodes[0].stdin = vec![0; 2];
        assert_eq!(
            validate(&large, &limits).unwrap_err(),
            RequestError::Size {
                what: "stdin of node",
                index: 0,
                len: 2,
                max: 1
            }
        );
        assert_eq!(
            validate(
                &request(),
                &Limits {
                    max_nodes: 2,
                    ..limits
                },
            )
            .unwrap_err(),
            RequestError::Count {
                what: "nodes",
                count: 3,
                min: 1,
                max: 2,
            }
        );
        rejects(
            &AttestRequest::default(),
            &RequestError::Count {
                what: "nodes",
                count: 0,
                min: 1,
                max: Limits::default().max_nodes,
            },
        );
    }
}
