//! The checks that make an observed execution signable: a complete SP1 proof of the same
//! execution would show the same statement.
use crate::{
    observation::{DigestWords, Observation, Word},
    program::Program,
};
use sha2::{Digest as _, Sha256};
use std::fmt;
use zkvm_tee_sp1::{KOALABEAR_PRIME, Statement};
use zkvm_tee_types::Digest;

/// A claim as a parent's `verify_sp1_proof` names it, and as the deferred-proofs digest chains
/// it: the verifying key's digest words and the public-values digest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChildClaim {
    pub vk_words: [u32; 8],
    pub public_values_digest: [u8; 32],
}

impl ChildClaim {
    /// The claim a statement makes, if its key is a packed verifying key.
    #[must_use]
    pub fn of(statement: &Statement) -> Option<Self> {
        Some(Self {
            vk_words: statement.program_vkey.words()?,
            public_values_digest: *statement.public_values_digest.as_bytes(),
        })
    }
}

/// An observation that passed [`check`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checked {
    pub statement: Statement,
    /// The statement's claim digest, which the enclave signs for a root.
    pub claim_digest: Digest,
    /// The statement as a parent's child.
    pub child: ChildClaim,
    /// Children the deferred-proofs digest chains.
    pub verified: usize,
}

/// The digest a word of [`CheckError`] is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DigestKind {
    /// `COMMIT`.
    PublicValues,
    /// `COMMIT_DEFERRED_PROOFS`.
    DeferredProofs,
}

impl fmt::Display for DigestKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::PublicValues => "public-values digest",
            Self::DeferredProofs => "deferred-proofs digest",
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckError {
    /// The program halted with another exit code than 0: a panic halts with 1, an exhausted
    /// input with 3. Onchain verifiers accept only 0.
    ExitCode(u32),
    /// A commitment outside the digest, or a word out of range: a public-values word above
    /// `u32::MAX`, or a deferred-proofs word that is not a `KoalaBear` element.
    WordRange {
        kind: DigestKind,
        index: u64,
        word: u64,
    },
    /// A digest word committed with two values. A proof asserts every commitment against the
    /// one committed digest, so no proof of this execution exists.
    WordConflict {
        kind: DigestKind,
        index: usize,
        first: u64,
        second: u64,
    },
    /// A digest word never committed. A complete proof needs both commitment flags, and a word
    /// left uncommitted would be the prover's choice.
    WordMissing { kind: DigestKind, index: usize },
    /// The executor's public-values digest differs from the commitments it recorded: an
    /// executor fault.
    ExecutorDigest,
    /// The committed public-values digest is not `sha256` of the public values: writes that
    /// bypassed the program's hasher, or commitments made in unconstrained mode.
    PublicValues {
        committed: [u8; 32],
        stream: [u8; 32],
    },
    /// The committed deferred-proofs digest is not the chain of this node's children, in their
    /// order: the program verified a claim no child backs.
    Deferred {
        committed: [u32; 8],
        expected: [u32; 8],
    },
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ExitCode(code) => write!(f, "the program halted with exit code {code}"),
            Self::WordRange { kind, index, word } => {
                write!(
                    f,
                    "{kind}: commitment of {word} to word {index}, out of range"
                )
            }
            Self::WordConflict {
                kind,
                index,
                first,
                second,
            } => write!(
                f,
                "{kind}: word {index} committed as {first} and as {second}"
            ),
            Self::WordMissing { kind, index } => write!(f, "{kind}: word {index} never committed"),
            Self::ExecutorDigest => {
                f.write_str("the executor's public-values digest differs from its commitments")
            }
            Self::PublicValues { committed, stream } => write!(
                f,
                "committed public-values digest {} is not sha256 {} of the public values",
                hex::encode(committed),
                hex::encode(stream)
            ),
            Self::Deferred {
                committed,
                expected,
            } => write!(
                f,
                "committed deferred-proofs digest {committed:?} is not the children's chain {expected:?}"
            ),
        }
    }
}

impl std::error::Error for CheckError {}

/// The eight committed words of one digest, each committed once or always with the same value,
/// and in range.
fn committed(
    digest: &DigestWords,
    kind: DigestKind,
    in_range: impl Fn(u64) -> bool,
) -> Result<[u64; 8], CheckError> {
    if let Some((index, word)) = digest.out_of_range {
        return Err(CheckError::WordRange { kind, index, word });
    }
    let mut out = [0_u64; 8];
    for (index, word) in digest.words.iter().enumerate() {
        out[index] = match *word {
            Word::Missing => return Err(CheckError::WordMissing { kind, index }),
            Word::Conflict { first, second } => {
                return Err(CheckError::WordConflict {
                    kind,
                    index,
                    first,
                    second,
                });
            }
            Word::Committed(word) if in_range(word) => word,
            Word::Committed(word) => {
                return Err(CheckError::WordRange {
                    kind,
                    index: index as u64,
                    word,
                });
            }
        };
    }
    Ok(out)
}

/// The deferred-proofs digest a complete proof reconstructs from `children`, in order:
/// `d_0 = 0` and `d_{i+1} = step(d_i, vk_i, pv_i)`, a child repeated as often as it appears.
/// `step` is the release's, which its adapter computes. The program computes the same chain as
/// it verifies its children, and commits it.
pub fn deferred_chain(
    children: &[ChildClaim],
    step: impl Fn([u32; 8], [u32; 8], [u8; 32]) -> [u32; 8],
) -> [u32; 8] {
    children.iter().fold([0; 8], |digest, child| {
        step(digest, child.vk_words, child.public_values_digest)
    })
}

/// Accept `observation` of `program`, with `children` as its deferred proofs, only if its exit
/// code and commitments are these:
/// 1. the program halted with exit code 0;
/// 2. each word of the public-values digest was committed with one value, and the digest is
///    `sha256` of the public values;
/// 3. each word of the deferred-proofs digest was committed with one `KoalaBear` element, and
///    the digest is the chain of the children, in their order, with the release's `step`
///    ([`deferred_chain`]).
///
/// The program's verifying key is the coordinator's derivation from the executed ELF.
/// # Errors
/// The first condition that fails.
/// # Panics
/// Only if `step` does: the words are checked to fit before they are narrowed.
pub fn check(
    observation: &Observation,
    program: &Program,
    children: &[ChildClaim],
    step: impl Fn([u32; 8], [u32; 8], [u8; 32]) -> [u32; 8],
) -> Result<Checked, CheckError> {
    if observation.exit_code != 0 {
        return Err(CheckError::ExitCode(observation.exit_code));
    }
    let words = committed(
        &observation.commitments.public_values,
        DigestKind::PublicValues,
        |word| u32::try_from(word).is_ok(),
    )?
    .map(|word| u32::try_from(word).expect("checked above"));
    if words != observation.digest_words {
        return Err(CheckError::ExecutorDigest);
    }
    let mut committed_digest = [0_u8; 32];
    let (chunks, _) = committed_digest.as_chunks_mut::<4>();
    for (chunk, word) in chunks.iter_mut().zip(words) {
        chunk.copy_from_slice(&word.to_le_bytes());
    }
    let stream: [u8; 32] = Sha256::digest(&observation.public_values).into();
    if committed_digest != stream {
        return Err(CheckError::PublicValues {
            committed: committed_digest,
            stream,
        });
    }
    let deferred = committed(
        &observation.commitments.deferred_proofs,
        DigestKind::DeferredProofs,
        |word| word < u64::from(KOALABEAR_PRIME),
    )?
    .map(|word| u32::try_from(word).expect("checked above"));
    let expected = deferred_chain(children, step);
    if deferred != expected {
        return Err(CheckError::Deferred {
            committed: deferred,
            expected,
        });
    }
    let statement = Statement {
        program_vkey: program.vkey(),
        public_values_digest: Digest::from(stream),
    };
    Ok(Checked {
        statement,
        claim_digest: statement.claim_digest(),
        child: ChildClaim {
            vk_words: program.vk_words(),
            public_values_digest: stream,
        },
        verified: children.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        observation::{Commitments, Stats},
        testing::{le_words, step},
    };
    use zkvm_tee_sp1::ProgramVKey;

    fn program() -> Program {
        Program::new(&[], [1, 2, 3, 4, 5, 6, 7, 8]).unwrap()
    }

    fn digest_words(words: [u64; 8]) -> DigestWords {
        let mut digest = DigestWords::default();
        for (index, word) in (0_u64..).zip(words) {
            digest.record(index, word);
        }
        digest
    }

    /// An honest execution that committed `public_values` and verified `children`.
    fn observation(public_values: &[u8], children: &[ChildClaim]) -> Observation {
        let words = le_words(Sha256::digest(public_values).into());
        Observation {
            exit_code: 0,
            public_values: public_values.to_vec(),
            digest_words: words,
            commitments: Commitments {
                public_values: digest_words(words.map(u64::from)),
                deferred_proofs: digest_words(deferred_chain(children, step).map(u64::from)),
            },
            stats: Stats::default(),
            stdout: String::new(),
            stderr: String::new(),
        }
    }

    fn child(seed: u8) -> ChildClaim {
        ChildClaim {
            vk_words: [u32::from(seed); 8],
            public_values_digest: [seed; 32],
        }
    }

    #[test]
    fn accepts_what_a_proof_would_show() {
        let children = [child(1), child(2), child(1)];
        let checked = check(&observation(b"out", &children), &program(), &children, step).unwrap();
        assert_eq!(checked.statement.program_vkey, program().vkey());
        assert_eq!(
            checked.statement.public_values_digest,
            zkvm_tee_sp1::public_values_digest(b"out")
        );
        assert_eq!(checked.claim_digest, checked.statement.claim_digest());
        assert_eq!(checked.child.vk_words, program().vk_words());
        assert_eq!(checked.verified, 3);
        // No children: the digest the program commits when it verifies nothing.
        assert_eq!(deferred_chain(&[], step), [0; 8]);
        check(&observation(b"", &[]), &program(), &[], step).unwrap();
    }

    #[test]
    fn the_chain_takes_each_child_in_order_as_often_as_it_appears() {
        let (a, b) = (child(1), child(2));
        let once =
            |digest, child: ChildClaim| step(digest, child.vk_words, child.public_values_digest);
        assert_eq!(deferred_chain(&[a], step), once([0; 8], a));
        assert_eq!(deferred_chain(&[a, b], step), once(once([0; 8], a), b));
        assert_eq!(deferred_chain(&[a, a], step), once(once([0; 8], a), a));
        assert_ne!(deferred_chain(&[a, b], step), deferred_chain(&[b, a], step));
        assert_ne!(deferred_chain(&[a, a], step), deferred_chain(&[a], step));
    }

    #[test]
    fn a_childs_key_is_its_packed_words() {
        let words = [9, 8, 7, 6, 5, 4, 3, KOALABEAR_PRIME - 1];
        let statement = Statement {
            program_vkey: ProgramVKey::from_words(words).unwrap(),
            public_values_digest: Digest::from([5; 32]),
        };
        assert_eq!(
            ChildClaim::of(&statement),
            Some(ChildClaim {
                vk_words: words,
                public_values_digest: [5; 32],
            })
        );
        // Bytes that pack no key: a leading bit, or words that are not `KoalaBear` elements.
        let mut wide = [0xff; 32];
        wide[0] = 0;
        for bytes in [[0xff; 32], wide] {
            let statement = Statement {
                program_vkey: ProgramVKey(bytes),
                ..statement
            };
            assert_eq!(ChildClaim::of(&statement), None);
        }
    }

    #[test]
    fn rejects_what_no_proof_shows() {
        let children = [child(1), child(2)];
        let honest = observation(b"out", &children);
        let program = program();
        let rejects = |observation: &Observation, children: &[ChildClaim]| {
            check(observation, &program, children, step).unwrap_err()
        };

        let mut panicked = honest.clone();
        panicked.exit_code = 1;
        assert_eq!(rejects(&panicked, &children), CheckError::ExitCode(1));

        let mut forged = honest.clone();
        forged.public_values = b"forged".to_vec();
        assert!(matches!(
            rejects(&forged, &children),
            CheckError::PublicValues { .. }
        ));

        let mut recommitted = honest.clone();
        recommitted.commitments.public_values.record(0, 0xdead_beef);
        assert!(matches!(
            rejects(&recommitted, &children),
            CheckError::WordConflict {
                kind: DigestKind::PublicValues,
                index: 0,
                ..
            }
        ));

        let mut missing = honest.clone();
        missing.commitments.deferred_proofs = DigestWords::default();
        assert_eq!(
            rejects(&missing, &children),
            CheckError::WordMissing {
                kind: DigestKind::DeferredProofs,
                index: 0
            }
        );

        let mut outside = honest.clone();
        outside.commitments.public_values.record(8, 0);
        assert!(matches!(
            rejects(&outside, &children),
            CheckError::WordRange { index: 8, .. }
        ));

        let mut wide = observation(b"out", &[]);
        wide.commitments.deferred_proofs = digest_words([u64::from(KOALABEAR_PRIME); 8]);
        assert!(matches!(
            rejects(&wide, &[]),
            CheckError::WordRange {
                kind: DigestKind::DeferredProofs,
                ..
            }
        ));

        let mut executor = honest.clone();
        executor.digest_words[3] ^= 1;
        assert_eq!(rejects(&executor, &children), CheckError::ExecutorDigest);

        // Children in another order, missing, or other than the ones verified.
        for other in [
            vec![child(2), child(1)],
            vec![],
            vec![child(1)],
            vec![child(1), child(3)],
            vec![child(1), child(2), child(2)],
        ] {
            assert!(matches!(
                rejects(&honest, &other),
                CheckError::Deferred { .. }
            ));
        }
    }
}
