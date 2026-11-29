//! The rules an execution must pass before its claim may be signed or assumed.
use crate::adapter::{Assumption, ExitCode, Observed, Recorded};
use std::{collections::BTreeSet, fmt};
use zkvm_tee_risc0::ok_claim_digest;
use zkvm_tee_types::Digest;

/// A checked execution: its `ok` claim and how many assumptions the children closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checked {
    pub claim_digest: Digest,
    pub closed: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckError {
    /// Not `Halted(0)`: only `ok` claims are signed or assumed.
    Exit(ExitCode),
    /// A non-zero input digest.
    Input(Digest),
    /// The executed image is not the program's image ID.
    ImageId { expected: Digest, executed: Digest },
    /// No journal: the Guest halted without an output.
    NoJournal,
    /// The final segment did not record a halt.
    NotTerminated,
    /// The Guest committed an output other than the executor's journal and assumption record.
    Output { committed: Digest, recorded: Digest },
    /// The executor matched a declared assumption with another entry (or a proven receipt).
    Alias(Box<Recorded>),
    /// An assumption no child of this node resolves.
    Unresolved(Assumption),
    /// The session claim has a pruned field.
    Malformed(&'static str),
    /// Without its assumptions, the session claim is not `ReceiptClaim::ok(image_id, journal)`.
    Claim { unconditional: Digest, ok: Digest },
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exit(exit_code) => write!(f, "exit code {exit_code:?}, not Halted(0)"),
            Self::Input(input) => write!(f, "input digest {input} is not zero"),
            Self::ImageId { expected, executed } => {
                write!(f, "executed image {executed}, expected {expected}")
            }
            Self::NoJournal => f.write_str("the Guest halted without a journal"),
            Self::NotTerminated => f.write_str("the final segment did not halt"),
            Self::Output {
                committed,
                recorded,
            } => write!(
                f,
                "the Guest committed output {committed}, the executor recorded {recorded}"
            ),
            Self::Alias(recorded) => {
                let Recorded { declared, matched } = recorded.as_ref();
                write!(
                    f,
                    "declared assumption {} (control root {}) was matched with ",
                    declared.claim, declared.control_root
                )?;
                match matched {
                    Some(matched) => write!(
                        f,
                        "{} (control root {})",
                        matched.claim, matched.control_root
                    ),
                    None => f.write_str("a proven receipt"),
                }
            }
            Self::Unresolved(assumption) => write!(
                f,
                "assumption {} (control root {}) is not resolved by a child",
                assumption.claim, assumption.control_root
            ),
            Self::Malformed(field) => write!(f, "session claim field `{field}` is pruned"),
            Self::Claim { unconditional, ok } => write!(
                f,
                "unconditional claim {unconditional} differs from ReceiptClaim::ok {ok}"
            ),
        }
    }
}

impl std::error::Error for CheckError {}

/// Accept an execution only if it yields `ReceiptClaim::ok(image_id, journal)` once its
/// assumptions are closed by `resolved`, the claims of its children.
///
/// Every rule is required:
/// - The executor builds the session output from the journal writes and assumption syscalls
///   it handled. The circuit proves the digest the Guest wrote at halt instead, and the
///   prover compares the two when it verifies the final segment. Without the same comparison,
///   a Guest writing its output outside `env` would get a claim signed that no proof exists for.
/// - `verify_assumption2` records any claim without a lookup, so execution success does not
///   mean the assumptions are resolved; the list is checked here.
/// - The committed output lists each assumption as the Guest declared it, but the executor's
///   session claim lists the entry it matched. For a declared control root 0 the executor
///   accepts an entry with the same claim and any control root, and it drops entries equal to
///   the keccak root it recomputed. A Guest could therefore declare `(c, 0)` for its own keccak
///   batch `c` and have it vanish from the session claim, although no receipt resolves `(c, 0)`
///   for the prover. Every declared assumption must have been matched by itself.
///
/// The adapter derives the digests of the recorded output and of the unconditional session
/// claim with the release's code. The `ok` claim is `zkvm-tee-risc0`'s, of the journal's digest
/// that the recorded output was built with.
/// # Errors
/// The first rule the execution breaks.
pub fn check(
    observed: &Observed,
    image_id: Digest,
    resolved: &BTreeSet<Digest>,
) -> Result<Checked, CheckError> {
    if observed.exit_code != ExitCode::Halted(0) {
        return Err(CheckError::Exit(observed.exit_code));
    }
    if observed.input != Digest::ZERO {
        return Err(CheckError::Input(observed.input));
    }
    if observed.pre_state != image_id {
        return Err(CheckError::ImageId {
            expected: image_id,
            executed: observed.pre_state,
        });
    }
    let output = observed.output.as_ref().ok_or(CheckError::NoJournal)?;
    let committed = observed.committed_output.ok_or(CheckError::NotTerminated)?;
    if committed != output.digest() {
        return Err(CheckError::Output {
            committed,
            recorded: output.digest(),
        });
    }
    // With every match exact, the session claim's list is the declared list less the entries
    // equal to the recomputed keccak root, which the prover resolves with the keccak proofs.
    if let Some(recorded) = observed
        .recorded
        .iter()
        .find(|recorded| recorded.matched != Some(recorded.declared))
    {
        return Err(CheckError::Alias(Box::new(*recorded)));
    }

    let session = observed
        .session
        .as_ref()
        .map_err(|&field| CheckError::Malformed(field))?;
    for assumption in &session.assumptions {
        let assumption = assumption.ok_or(CheckError::Malformed("assumption"))?;
        if assumption.control_root != Digest::ZERO || !resolved.contains(&assumption.claim) {
            return Err(CheckError::Unresolved(assumption));
        }
    }

    let ok = ok_claim_digest(image_id, output.journal_digest());
    if session.unconditional != ok {
        return Err(CheckError::Claim {
            unconditional: session.unconditional,
            ok,
        });
    }
    Ok(Checked {
        claim_digest: ok,
        closed: session.assumptions.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapter::{RecordedOutput, SessionClaim, Stats};
    use zkvm_tee_risc0::journal_digest;

    const IMAGE: Digest = Digest::from_bytes([1; 32]);
    const CHILD: Digest = Digest::from_bytes([2; 32]);
    const KECCAK_ROOT: Digest = Digest::from_bytes([3; 32]);
    const KECCAK_CONTROL: Digest = Digest::from_bytes([9; 32]);
    /// The recorded output digest, which the adapter computes and the checks only compare.
    const OUTPUT: Digest = Digest::from_bytes([4; 32]);

    const fn assumption(claim: Digest, control_root: Digest) -> Assumption {
        Assumption {
            claim,
            control_root,
        }
    }

    /// Declared and matched by itself.
    const fn exact(assumption: Assumption) -> Recorded {
        Recorded {
            declared: assumption,
            matched: Some(assumption),
        }
    }

    fn ok() -> Digest {
        ok_claim_digest(IMAGE, journal_digest(b"journal"))
    }

    /// An honest execution that assumed `CHILD` and a keccak root the executor closed.
    fn honest() -> Observed {
        Observed {
            exit_code: ExitCode::Halted(0),
            pre_state: IMAGE,
            input: Digest::ZERO,
            output: Some(RecordedOutput::new(b"journal".to_vec(), |_| OUTPUT)),
            recorded: vec![
                exact(assumption(CHILD, Digest::ZERO)),
                exact(assumption(KECCAK_ROOT, KECCAK_CONTROL)),
            ],
            session: Ok(SessionClaim {
                assumptions: vec![Some(assumption(CHILD, Digest::ZERO))],
                unconditional: ok(),
            }),
            committed_output: Some(OUTPUT),
            stats: Stats::default(),
            stdout: Vec::new(),
            stderr: Vec::new(),
        }
    }

    fn resolved() -> BTreeSet<Digest> {
        BTreeSet::from([CHILD])
    }

    /// The error of `observed`, as the protocol reports it.
    fn refusal(observed: &Observed, resolved: &BTreeSet<Digest>) -> String {
        check(observed, IMAGE, resolved).unwrap_err().to_string()
    }

    #[test]
    fn honest_execution_gives_the_ok_claim() {
        assert_eq!(
            check(&honest(), IMAGE, &resolved()),
            Ok(Checked {
                claim_digest: ok(),
                closed: 1,
            })
        );
    }

    #[test]
    fn each_rule_rejects_on_its_own() {
        for (exit_code, name) in [
            (ExitCode::Halted(1), "Halted(1)"),
            (ExitCode::Paused(0), "Paused(0)"),
            (ExitCode::SystemSplit, "SystemSplit"),
            (ExitCode::SessionLimit, "SessionLimit"),
        ] {
            let observed = Observed {
                exit_code,
                ..honest()
            };
            assert_eq!(
                check(&observed, IMAGE, &resolved()),
                Err(CheckError::Exit(exit_code))
            );
            assert_eq!(
                refusal(&observed, &resolved()),
                format!("exit code {name}, not Halted(0)")
            );
        }
        let input = Observed {
            input: Digest::from_bytes([5; 32]),
            ..honest()
        };
        assert_eq!(
            check(&input, IMAGE, &resolved()),
            Err(CheckError::Input(Digest::from_bytes([5; 32])))
        );
        assert_eq!(
            check(&honest(), CHILD, &resolved()),
            Err(CheckError::ImageId {
                expected: CHILD,
                executed: IMAGE
            })
        );
        let silent = Observed {
            output: None,
            ..honest()
        };
        assert_eq!(
            check(&silent, IMAGE, &resolved()),
            Err(CheckError::NoJournal)
        );
        let running = Observed {
            committed_output: None,
            ..honest()
        };
        assert_eq!(
            check(&running, IMAGE, &resolved()),
            Err(CheckError::NotTerminated)
        );
    }

    #[test]
    fn output_must_be_the_one_the_guest_committed() {
        let other = Digest::from_bytes([6; 32]);
        let observed = Observed {
            committed_output: Some(other),
            ..honest()
        };
        assert_eq!(
            check(&observed, IMAGE, &resolved()),
            Err(CheckError::Output {
                committed: other,
                recorded: OUTPUT
            })
        );
    }

    #[test]
    fn declared_assumptions_require_exact_matches() {
        let alias = Recorded {
            declared: assumption(KECCAK_ROOT, Digest::ZERO),
            matched: Some(assumption(KECCAK_ROOT, KECCAK_CONTROL)),
        };
        let proven = Recorded {
            declared: assumption(KECCAK_ROOT, KECCAK_CONTROL),
            matched: None,
        };
        for recorded in [alias, proven] {
            let mut observed = honest();
            observed.recorded[1] = recorded;
            assert_eq!(
                check(&observed, IMAGE, &resolved()),
                Err(CheckError::Alias(Box::new(recorded)))
            );
        }
        let mut observed = honest();
        observed.recorded[1] = proven;
        assert!(refusal(&observed, &resolved()).ends_with(" was matched with a proven receipt"));
    }

    #[test]
    fn assumptions_must_be_children_with_control_root_zero() {
        assert_eq!(
            check(&honest(), IMAGE, &BTreeSet::new()),
            Err(CheckError::Unresolved(assumption(CHILD, Digest::ZERO)))
        );
        // A claim of a child, but under another control root.
        let foreign = assumption(CHILD, Digest::from_bytes([7; 32]));
        let mut observed = honest();
        observed.session.as_mut().unwrap().assumptions = vec![Some(foreign)];
        assert_eq!(
            check(&observed, IMAGE, &resolved()),
            Err(CheckError::Unresolved(foreign))
        );
    }

    #[test]
    fn session_claim_checks_report_first_pruned_or_unresolved_field() {
        for field in ["output", "assumptions"] {
            let observed = Observed {
                session: Err(field),
                ..honest()
            };
            assert_eq!(
                check(&observed, IMAGE, &resolved()),
                Err(CheckError::Malformed(field))
            );
        }
        // Assumptions are checked in order: an unresolved one before a pruned one is reported.
        let unresolved = assumption(Digest::from_bytes([8; 32]), Digest::ZERO);
        for (assumptions, expected) in [
            (
                vec![None, Some(unresolved)],
                CheckError::Malformed("assumption"),
            ),
            (
                vec![Some(unresolved), None],
                CheckError::Unresolved(unresolved),
            ),
        ] {
            let mut observed = honest();
            observed.session.as_mut().unwrap().assumptions = assumptions;
            assert_eq!(check(&observed, IMAGE, &resolved()), Err(expected));
        }
    }

    #[test]
    fn unconditional_claim_must_match_recomputed_ok_claim() {
        // A session claim with another field, or another journal, than the `ok` claim's.
        let other = Digest::from_bytes([10; 32]);
        let mut observed = honest();
        observed.session.as_mut().unwrap().unconditional = other;
        assert_eq!(
            check(&observed, IMAGE, &resolved()),
            Err(CheckError::Claim {
                unconditional: other,
                ok: ok()
            })
        );
        // The `ok` claim is of the observed journal.
        let observed = Observed {
            output: Some(RecordedOutput::new(b"other".to_vec(), |_| OUTPUT)),
            ..honest()
        };
        assert_eq!(
            check(&observed, IMAGE, &resolved()),
            Err(CheckError::Claim {
                unconditional: ok(),
                ok: ok_claim_digest(IMAGE, journal_digest(b"other"))
            })
        );
    }

    #[test]
    fn recorded_output_uses_journal_digest() {
        let output = RecordedOutput::new(b"journal".to_vec(), |journal| {
            assert_eq!(journal, journal_digest(b"journal"));
            OUTPUT
        });
        assert_eq!(output.journal_digest(), journal_digest(b"journal"));
        assert_eq!(output.digest(), OUTPUT);
        assert_eq!(output.into_journal(), b"journal");
    }
}
