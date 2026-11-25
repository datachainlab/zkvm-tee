//! Structural mechanisms; each engine owns its validation order and VM-specific node rules.
use sha2::{Digest as _, Sha256};
use std::{collections::HashSet, fmt};
use zkvm_tee_protocol::{ChildRef, PeerClaim, Program};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RequestError {
    /// Too few or too many entries of a kind.
    Count {
        what: &'static str,
        count: usize,
        min: usize,
        max: usize,
    },
    /// An entry, or a node's entries together, is too large.
    Size {
        what: &'static str,
        index: usize,
        len: usize,
        max: usize,
    },
    /// Entry `at` refers to an index that does not exist or is not earlier.
    Index {
        what: &'static str,
        at: usize,
        index: u32,
    },
    /// The same entry appears twice.
    Duplicate { what: &'static str, index: usize },
    /// The root does not use the entry.
    Unused { what: &'static str, index: usize },
}

impl fmt::Display for RequestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Count {
                what,
                count,
                min,
                max,
            } => {
                write!(f, "{count} {what}, allowed {min}..={max}")
            }
            Self::Size {
                what,
                index,
                len,
                max,
            } => {
                write!(f, "{what} {index} has {len} bytes, more than {max}")
            }
            Self::Index { what, at, index } => write!(
                f,
                "entry {at} refers to {what} {index}, which is not available"
            ),
            Self::Duplicate { what, index } => write!(f, "{what} {index} is a duplicate"),
            Self::Unused { what, index } => write!(f, "{what} {index} is not used by the root"),
        }
    }
}

impl std::error::Error for RequestError {}

/// # Errors
/// The count is outside the inclusive bounds.
pub fn count(what: &'static str, count: usize, min: usize, max: usize) -> Result<(), RequestError> {
    if (min..=max).contains(&count) {
        Ok(())
    } else {
        Err(RequestError::Count {
            what,
            count,
            min,
            max,
        })
    }
}

/// # Errors
/// The byte length exceeds the limit.
pub fn size(what: &'static str, index: usize, len: usize, max: usize) -> Result<(), RequestError> {
    if len <= max {
        Ok(())
    } else {
        Err(RequestError::Size {
            what,
            index,
            len,
            max,
        })
    }
}

/// # Errors
/// The referenced index is not below the exclusive bound.
pub fn index(
    what: &'static str,
    at: usize,
    index: u32,
    bound: usize,
) -> Result<usize, RequestError> {
    usize::try_from(index)
        .ok()
        .filter(|index| *index < bound)
        .ok_or(RequestError::Index { what, at, index })
}

/// Check program sizes and uniqueness, returning the SHA-256 of each program in request order.
/// # Errors
/// The first oversized or duplicate program, checking size before hashing each entry.
pub fn programs(programs: &[Program], max_bytes: usize) -> Result<Vec<[u8; 32]>, RequestError> {
    let mut digests = Vec::with_capacity(programs.len());
    let mut seen = HashSet::new();
    for (i, program) in programs.iter().enumerate() {
        size("program", i, program.0.len(), max_bytes)?;
        let digest: [u8; 32] = Sha256::digest(&program.0).into();
        if !seen.insert(digest) {
            return Err(RequestError::Duplicate {
                what: "program",
                index: i,
            });
        }
        digests.push(digest);
    }
    Ok(digests)
}

/// Check peer document sizes and uniqueness. Cryptographic admission belongs to the runtime.
/// # Errors
/// The first oversized or duplicate document, checking size before uniqueness for each peer.
pub fn peers(peers: &[PeerClaim], max_bytes: usize) -> Result<(), RequestError> {
    let mut seen = HashSet::new();
    for (i, peer) in peers.iter().enumerate() {
        size(
            "peer claim document",
            i,
            peer.document.document.len(),
            max_bytes,
        )?;
        if !seen.insert(&peer.document) {
            return Err(RequestError::Duplicate {
                what: "peer claim document",
                index: i,
            });
        }
    }
    Ok(())
}

/// Require that the root (last node) uses every node, program and peer. Each item gives a
/// node's program index and children, in request order. One reverse pass suffices because
/// children precede parents. Repeated children have no effect on reachability.
///
/// The caller must first check that nodes are nonempty, every index is in range, and node
/// children refer only to earlier nodes. This helper does not replace those checks.
/// # Errors
/// The highest unused node, then the first unused program, then the first unused peer.
/// # Panics
/// Nodes are empty or an index is out of range; callers validate both before this step.
pub fn reach<'a>(
    nodes: impl ExactSizeIterator<Item = (u32, &'a [ChildRef])> + DoubleEndedIterator,
    program_count: usize,
    peer_count: usize,
) -> Result<(), RequestError> {
    let mut used_nodes = vec![false; nodes.len()];
    let mut programs = vec![false; program_count];
    let mut peers = vec![false; peer_count];
    used_nodes[nodes.len() - 1] = true;
    for (i, (program, children)) in nodes.enumerate().rev() {
        if !used_nodes[i] {
            return Err(RequestError::Unused {
                what: "node",
                index: i,
            });
        }
        programs[program as usize] = true;
        for child in children {
            match *child {
                ChildRef::Node(j) => used_nodes[j as usize] = true,
                ChildRef::Peer(j) => peers[j as usize] = true,
            }
        }
    }
    for (what, used) in [("program", &programs), ("peer claim", &peers)] {
        if let Some(index) = used.iter().position(|used| !used) {
            return Err(RequestError::Unused { what, index });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use zkvm_tee_types::{Digest, Evidence, PeerTimes, PlatformKind};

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

    #[test]
    fn hashes_programs_in_order_and_rejects_duplicates() {
        let mut blobs = vec![Program(b"abc".to_vec()), Program(vec![1])];
        assert_eq!(
            programs(&blobs, 3).unwrap()[0],
            [
                0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae,
                0x22, 0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61,
                0xf2, 0x00, 0x15, 0xad,
            ]
        );
        blobs[1] = blobs[0].clone();
        assert_eq!(
            programs(&blobs, 3),
            Err(RequestError::Duplicate {
                what: "program",
                index: 1,
            })
        );
        assert_eq!(
            programs(&blobs, 2),
            Err(RequestError::Size {
                what: "program",
                index: 0,
                len: 3,
                max: 2,
            })
        );
    }

    #[test]
    fn bounds_documents_and_rejects_reuse_even_for_another_claim() {
        let mut claims = vec![peer(1), peer(2)];
        peers(&claims, 3).unwrap();
        claims[1].document = claims[0].document.clone();
        assert_eq!(
            peers(&claims, 3),
            Err(RequestError::Duplicate {
                what: "peer claim document",
                index: 1,
            })
        );
        assert_eq!(
            peers(&claims, 2),
            Err(RequestError::Size {
                what: "peer claim document",
                index: 0,
                len: 3,
                max: 2,
            })
        );
    }

    #[test]
    fn reaches_shared_and_repeated_children_in_one_reverse_pass() {
        let children = [
            vec![],
            vec![ChildRef::Node(0), ChildRef::Peer(0)],
            vec![
                ChildRef::Node(1),
                ChildRef::Node(0),
                ChildRef::Node(0),
                ChildRef::Peer(1),
            ],
        ];
        reach(
            [0, 0, 1]
                .into_iter()
                .zip(children.iter().map(Vec::as_slice)),
            2,
            2,
        )
        .unwrap();
        let chain: Vec<Vec<_>> = (0_u32..256)
            .map(|i| i.checked_sub(1).map(ChildRef::Node).into_iter().collect())
            .collect();
        reach(chain.iter().map(|children| (0, children.as_slice())), 1, 0).unwrap();
    }

    #[test]
    fn unused_entries_keep_node_then_program_then_peer_precedence() {
        assert_eq!(
            reach([(0, &[][..]), (0, &[][..]), (0, &[][..])].into_iter(), 2, 1),
            Err(RequestError::Unused {
                what: "node",
                index: 1
            })
        );
        assert_eq!(
            reach([(0, &[][..])].into_iter(), 2, 1),
            Err(RequestError::Unused {
                what: "program",
                index: 1
            })
        );
        assert_eq!(
            reach([(0, &[][..])].into_iter(), 1, 1),
            Err(RequestError::Unused {
                what: "peer claim",
                index: 0
            })
        );
    }
}
