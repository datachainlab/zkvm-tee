//! The core's adapter for this release: the digest of each program's verifying key, its
//! executor, and the step of the deferred-proofs digest that its recursion computes.
use crate::{Backend, program::CoreSetup};
use slop_algebra::{AbstractField, PrimeField32};
use sp1_primitives::{SP1Field, hash_deferred_proof};
use zkvm_tee_sp1_core::{
    Adapter, BackendError, Bounds, NodeInput, Observation, Program, ProgramError,
};

/// `zkvm-tee-sp1-core`'s adapter on this release's crates, executing with `B`. The engine
/// loads one program at a time, so one verifying key is derived at a time.
pub struct ReleaseAdapter<B> {
    backend: B,
    setup: CoreSetup,
}

impl<B: Backend> ReleaseAdapter<B> {
    #[must_use]
    pub fn new(backend: B, setup: CoreSetup) -> Self {
        Self { backend, setup }
    }
}

impl<B: Backend> Adapter for ReleaseAdapter<B> {
    fn vk_words(&self, elf: &[u8], max_image_bytes: u64) -> Result<[u32; 8], ProgramError> {
        self.setup.vk_words(elf, max_image_bytes)
    }

    fn execute(
        &self,
        program: &Program,
        input: &NodeInput<'_>,
        bounds: &Bounds,
    ) -> Result<Observation, BackendError> {
        self.backend.execute(program, input, bounds)
    }

    fn deferred_step(
        &self,
        digest: [u32; 8],
        vk_words: [u32; 8],
        public_values_digest: [u8; 32],
    ) -> [u32; 8] {
        deferred_step(digest, vk_words, public_values_digest)
    }
}

/// This release's step of the deferred-proofs digest: `poseidon2(d || vk || pv)` over
/// `KoalaBear`, with the public-values digest's bytes as elements. The digest's and the key's
/// words are `KoalaBear` elements: the digest's are a step's or zero, and a child's key words
/// are a derived key's or a packed key's.
fn deferred_step(digest: [u32; 8], vk_words: [u32; 8], public_values_digest: [u8; 32]) -> [u32; 8] {
    hash_deferred_proof(
        &digest.map(SP1Field::from_canonical_u32),
        &vk_words.map(SP1Field::from_canonical_u32),
        &public_values_digest.map(SP1Field::from_canonical_u8),
    )
    .map(|element| element.as_canonical_u32())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest as _, Sha256};
    use zkvm_tee_sp1::{KOALABEAR_PRIME, ProgramVKey};
    use zkvm_tee_sp1_core::{ChildClaim, Commitments, DigestWords, Stats};

    /// The checks written with this release's field and hash, the chain kept in field elements
    /// from child to child.
    mod reference {
        use sha2::{Digest as _, Sha256};
        use slop_algebra::{AbstractField, PrimeField32};
        use sp1_primitives::{SP1Field, hash_deferred_proof};
        use std::fmt;
        use zkvm_tee_sp1::{KOALABEAR_PRIME, Statement};
        use zkvm_tee_sp1_core::{ChildClaim, DigestWords, Observation, Program, Word};
        use zkvm_tee_types::Digest;

        #[derive(Clone, Copy)]
        pub(super) enum DigestKind {
            PublicValues,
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

        pub(super) enum CheckError {
            ExitCode(u32),
            WordRange {
                kind: DigestKind,
                index: u64,
                word: u64,
            },
            WordConflict {
                kind: DigestKind,
                index: usize,
                first: u64,
                second: u64,
            },
            WordMissing {
                kind: DigestKind,
                index: usize,
            },
            ExecutorDigest,
            PublicValues {
                committed: [u8; 32],
                stream: [u8; 32],
            },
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
                    Self::WordMissing { kind, index } => {
                        write!(f, "{kind}: word {index} never committed")
                    }
                    Self::ExecutorDigest => f.write_str(
                        "the executor's public-values digest differs from its commitments",
                    ),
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

        pub(super) fn deferred_chain(children: &[ChildClaim]) -> [u32; 8] {
            children
                .iter()
                .fold([SP1Field::zero(); 8], |digest, child| {
                    hash_deferred_proof(
                        &digest,
                        &child.vk_words.map(SP1Field::from_canonical_u32),
                        &child.public_values_digest.map(SP1Field::from_canonical_u8),
                    )
                })
                .map(|element| element.as_canonical_u32())
        }

        /// The claim digest, the claim as a parent's child, and the children verified.
        pub(super) fn check(
            observation: &Observation,
            program: &Program,
            children: &[ChildClaim],
        ) -> Result<(Digest, ChildClaim, usize), CheckError> {
            if observation.exit_code != 0 {
                return Err(CheckError::ExitCode(observation.exit_code));
            }
            let words = committed(
                &observation.commitments.public_values,
                DigestKind::PublicValues,
                |word| u32::try_from(word).is_ok(),
            )?
            .map(|word| u32::try_from(word).unwrap());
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
            .map(|word| u32::try_from(word).unwrap());
            let expected = deferred_chain(children);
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
            Ok((
                statement.claim_digest(),
                ChildClaim {
                    vk_words: program.vk_words(),
                    public_values_digest: stream,
                },
                children.len(),
            ))
        }
    }

    fn digest_words(words: [u64; 8]) -> DigestWords {
        let mut digest = DigestWords::default();
        for (index, word) in (0_u64..).zip(words) {
            digest.record(index, word);
        }
        digest
    }

    fn le_words(bytes: [u8; 32]) -> [u32; 8] {
        core::array::from_fn(|i| u32::from_le_bytes(bytes[4 * i..4 * i + 4].try_into().unwrap()))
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
                deferred_proofs: digest_words(reference::deferred_chain(children).map(u64::from)),
            },
            stats: Stats::default(),
            stdout: String::new(),
            stderr: String::new(),
        }
    }

    fn program() -> Program {
        Program::new(&[], [1, 2, 3, 4, 5, 6, 7, KOALABEAR_PRIME - 1]).unwrap()
    }

    /// Children whose key words span the field: small words, the largest element, and the
    /// words of a step's output.
    fn children() -> [ChildClaim; 3] {
        let a = ChildClaim {
            vk_words: [1; 8],
            public_values_digest: [1; 32],
        };
        let b = ChildClaim {
            vk_words: [KOALABEAR_PRIME - 1; 8],
            public_values_digest: [0xff; 32],
        };
        let c = ChildClaim {
            vk_words: deferred_step([7; 8], [8; 8], [9; 32]),
            public_values_digest: Sha256::digest(b"c").into(),
        };
        [a, b, c]
    }

    /// Executions, each with the children it is checked against.
    fn executions() -> Vec<(&'static str, Observation, Vec<ChildClaim>)> {
        let [a, b, c] = children();
        let mut cases = Vec::new();
        for (name, verified) in [
            ("no children", vec![]),
            ("two children", vec![a, b]),
            ("reversed", vec![b, a]),
            ("one child twice", vec![a, a]),
            ("a child twice among others", vec![c, a, b, a]),
        ] {
            let honest = observation(b"out", &verified);
            cases.push((name, honest.clone(), verified.clone()));
            // The chain of other children than the ones verified.
            for (other, children) in [
                (
                    "reordered",
                    verified.iter().rev().copied().collect::<Vec<_>>(),
                ),
                ("one more", [&verified[..], &[c]].concat()),
                ("one less", verified.iter().skip(1).copied().collect()),
                ("repeated", [&verified[..], &verified[..]].concat()),
            ] {
                if children != verified {
                    cases.push((other, honest.clone(), children));
                }
            }
        }
        let verified = vec![a, b];
        let honest = observation(b"out", &verified);
        let mut case = |name, change: &dyn Fn(&mut Observation)| {
            let mut observation = honest.clone();
            change(&mut observation);
            cases.push((name, observation, verified.clone()));
        };
        case("exit code", &|observation| observation.exit_code = 1);
        case("forged public values", &|observation| {
            observation.public_values = b"forged".to_vec();
        });
        case("public word conflict", &|observation| {
            observation.commitments.public_values.record(0, 0xdead_beef);
        });
        case("deferred word conflict", &|observation| {
            observation.commitments.deferred_proofs.record(5, 1);
        });
        case("deferred words missing", &|observation| {
            observation.commitments.deferred_proofs = DigestWords::default();
        });
        case("public word missing", &|observation| {
            observation.commitments.public_values.words[7] = zkvm_tee_sp1_core::Word::Missing;
        });
        case("public word outside", &|observation| {
            observation.commitments.public_values.record(8, 0);
        });
        case("public word too wide", &|observation| {
            observation.commitments.public_values.words[2] =
                zkvm_tee_sp1_core::Word::Committed(u64::from(u32::MAX) + 1);
        });
        case("deferred word outside the field", &|observation| {
            observation.commitments.deferred_proofs = digest_words([u64::from(KOALABEAR_PRIME); 8]);
        });
        case("executor digest", &|observation| {
            observation.digest_words[3] ^= 1;
        });
        cases
    }

    #[test]
    fn the_core_decides_as_the_checks_on_the_releases_field() {
        let program = program();
        let mut accepted = 0;
        for (name, observation, children) in executions() {
            let expected = reference::check(&observation, &program, &children)
                .map_err(|error| error.to_string());
            let actual = zkvm_tee_sp1_core::check(&observation, &program, &children, deferred_step)
                .map(|checked| (checked.claim_digest, checked.child, checked.verified))
                .map_err(|error| error.to_string());
            assert_eq!(actual, expected, "{name}");
            accepted += usize::from(actual.is_ok());
        }
        assert_eq!(accepted, 5, "only the honest executions are accepted");
    }

    #[test]
    fn a_steps_words_are_elements() {
        let [_, _, c] = children();
        // So they enter the next step unchanged, and pack as a key does.
        assert!(c.vk_words.iter().all(|word| *word < KOALABEAR_PRIME));
        assert_eq!(
            ProgramVKey::from_words(c.vk_words).and_then(|vkey| vkey.words()),
            Some(c.vk_words)
        );
    }
}
