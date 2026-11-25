//! The core's adapter for this release: its programs, its executor, and the digests of what the
//! executor observed that need RISC Zero's types.
use crate::{
    backend::{Backend, Observation},
    digest::{from_risc0, to_risc0},
    program::load_program,
};
use risc0_zkvm::{Assumptions, MaybePruned, Output, ReceiptClaim, sha::Digestible};
use std::{collections::BTreeSet, mem};
use zkvm_tee_risc0_core::{
    Adapter, Assumption, BackendError, Bounds, ExitCode, NodeInput, Observed, Program,
    ProgramError, Recorded, RecordedOutput, SessionClaim,
};
use zkvm_tee_types::Digest;

/// `zkvm-tee-risc0-core`'s adapter on this release's crates, executing with `B`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ReleaseAdapter<B>(pub B);

impl<B: Backend> Adapter for ReleaseAdapter<B> {
    fn load(&self, blob: &[u8], max_image_bytes: u64) -> Result<Program, ProgramError> {
        load_program(blob, max_image_bytes)
    }

    fn execute(
        &self,
        program: &Program,
        input: &NodeInput<'_>,
        resolved: &BTreeSet<Digest>,
        bounds: &Bounds,
    ) -> Result<Observed, BackendError> {
        self.0
            .execute(program, input, resolved, bounds)
            .map(observed)
    }
}

/// The executor's report as the core's checks take it, with the two digests that this
/// release's types define. A missing journal and the session claim's pruned fields stay apart,
/// so that the checks refuse each for its own reason, in their order.
fn observed(observation: Observation) -> Observed {
    let declared = Assumptions(
        observation
            .recorded
            .iter()
            .map(|recorded| recorded.declared.clone().into())
            .collect(),
    );
    let output = observation.journal.map(|journal| {
        RecordedOutput::new(journal, |journal_digest| {
            from_risc0(
                Output {
                    journal: MaybePruned::Pruned(to_risc0(journal_digest)),
                    assumptions: declared.into(),
                }
                .digest(),
            )
        })
    });
    Observed {
        exit_code: exit_code(observation.exit_code),
        pre_state: from_risc0(observation.pre_state),
        input: from_risc0(observation.input),
        output,
        recorded: observation
            .recorded
            .iter()
            .map(|recorded| Recorded {
                declared: assumption(&recorded.declared),
                matched: recorded.matched.as_ref().map(assumption),
            })
            .collect(),
        session: session(observation.claim),
        committed_output: observation.committed_output.map(from_risc0),
        stats: observation.stats,
        stdout: observation.stdout,
        stderr: observation.stderr,
    }
}

/// The session claim's assumptions, and its digest once its output lists none: the claim as
/// it is, with that list alone emptied.
fn session(mut claim: ReceiptClaim) -> Result<SessionClaim, &'static str> {
    let output = claim
        .output
        .as_value_mut()
        .map_err(|_| "output")?
        .as_mut()
        .ok_or("output")?;
    let assumptions = mem::replace(&mut output.assumptions, Assumptions(Vec::new()).into())
        .value()
        .map_err(|_| "assumptions")?;
    Ok(SessionClaim {
        assumptions: assumptions
            .0
            .iter()
            .map(|assumption| assumption.as_value().ok().map(self::assumption))
            .collect(),
        unconditional: from_risc0(claim.digest()),
    })
}

fn assumption(assumption: &risc0_zkvm::Assumption) -> Assumption {
    Assumption {
        claim: from_risc0(assumption.claim),
        control_root: from_risc0(assumption.control_root),
    }
}

fn exit_code(exit_code: risc0_zkvm::ExitCode) -> ExitCode {
    use risc0_zkvm::ExitCode::{Halted, Paused, SessionLimit, SystemSplit};
    match exit_code {
        Halted(user) => ExitCode::Halted(user),
        Paused(user) => ExitCode::Paused(user),
        SystemSplit => ExitCode::SystemSplit,
        SessionLimit => ExitCode::SessionLimit,
        other => {
            let (system, user) = other.into_pair();
            ExitCode::Other { system, user }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::Recorded as Executed;
    use risc0_zkvm::{Assumption, ExitCode, sha::Digest};
    use zkvm_tee_risc0::journal_digest;
    use zkvm_tee_risc0_core::Stats;

    const IMAGE: Digest = Digest::new([1; 8]);
    const CHILD: Digest = Digest::new([2; 8]);
    const KECCAK_ROOT: Digest = Digest::new([3; 8]);

    /// The checks written directly on the executor's types: the core's rules, with the digests
    /// they compare computed where they are used.
    mod reference {
        use crate::backend::{Observation, Recorded};
        use crate::to_risc0;
        use risc0_zkvm::{
            Assumption, Assumptions, ExitCode, MaybePruned, Output, ReceiptClaim,
            sha::{Digest, Digestible},
        };
        use std::{collections::BTreeSet, fmt};
        use zkvm_tee_risc0::journal_digest;

        pub(super) struct Checked {
            pub(super) claim_digest: Digest,
            pub(super) closed: usize,
        }

        pub(super) enum CheckError {
            Exit(ExitCode),
            Input(Digest),
            ImageId { expected: Digest, executed: Digest },
            NoJournal,
            NotTerminated,
            Output { committed: Digest, recorded: Digest },
            Alias(Box<Recorded>),
            Unresolved(Assumption),
            Malformed(&'static str),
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

        pub(super) fn check(
            observation: &Observation,
            image_id: Digest,
            resolved: &BTreeSet<Digest>,
        ) -> Result<Checked, CheckError> {
            if observation.exit_code != ExitCode::Halted(0) {
                return Err(CheckError::Exit(observation.exit_code));
            }
            if observation.input != Digest::ZERO {
                return Err(CheckError::Input(observation.input));
            }
            if observation.pre_state != image_id {
                return Err(CheckError::ImageId {
                    expected: image_id,
                    executed: observation.pre_state,
                });
            }
            let journal = MaybePruned::Pruned(to_risc0(journal_digest(
                observation.journal.as_ref().ok_or(CheckError::NoJournal)?,
            )));
            let committed = observation
                .committed_output
                .ok_or(CheckError::NotTerminated)?;
            let recorded = Output {
                journal: journal.clone(),
                assumptions: Assumptions(
                    observation
                        .recorded
                        .iter()
                        .map(|recorded| recorded.declared.clone().into())
                        .collect(),
                )
                .into(),
            }
            .digest();
            if committed != recorded {
                return Err(CheckError::Output {
                    committed,
                    recorded,
                });
            }
            if let Some(recorded) = observation
                .recorded
                .iter()
                .find(|recorded| recorded.matched.as_ref() != Some(&recorded.declared))
            {
                return Err(CheckError::Alias(Box::new(recorded.clone())));
            }
            let output = observation
                .claim
                .output
                .as_value()
                .map_err(|_| CheckError::Malformed("output"))?
                .as_ref()
                .ok_or(CheckError::Malformed("output"))?;
            let assumptions = output
                .assumptions
                .as_value()
                .map_err(|_| CheckError::Malformed("assumptions"))?;
            for assumption in &assumptions.0 {
                let assumption = assumption
                    .as_value()
                    .map_err(|_| CheckError::Malformed("assumption"))?;
                if assumption.control_root != Digest::ZERO || !resolved.contains(&assumption.claim)
                {
                    return Err(CheckError::Unresolved(assumption.clone()));
                }
            }
            let ok = ReceiptClaim::ok(image_id, journal).digest();
            let unconditional = ReceiptClaim {
                output: Some(Output {
                    journal: output.journal.clone(),
                    assumptions: Assumptions(Vec::new()).into(),
                })
                .into(),
                ..observation.claim.clone()
            }
            .digest();
            if unconditional != ok {
                return Err(CheckError::Claim { unconditional, ok });
            }
            Ok(Checked {
                claim_digest: ok,
                closed: assumptions.0.len(),
            })
        }
    }

    fn assumption(claim: Digest, control_root: Digest) -> Assumption {
        Assumption {
            claim,
            control_root,
        }
    }

    /// An output as the executor's session claim gives it: the journal by its digest.
    fn output(journal: &[u8], assumptions: &[MaybePruned<Assumption>]) -> Output {
        Output {
            journal: MaybePruned::Pruned(to_risc0(journal_digest(journal))),
            assumptions: Assumptions(assumptions.to_vec()).into(),
        }
    }

    fn values(assumptions: &[Assumption]) -> Vec<MaybePruned<Assumption>> {
        assumptions.iter().cloned().map(Into::into).collect()
    }

    /// Declared and matched by itself.
    fn exact(assumption: &Assumption) -> Executed {
        Executed {
            declared: assumption.clone(),
            matched: Some(assumption.clone()),
        }
    }

    fn declared(observation: &Observation) -> Vec<Assumption> {
        observation
            .recorded
            .iter()
            .map(|recorded| recorded.declared.clone())
            .collect()
    }

    /// The Guest's committed output for the declared assumptions of `observation`.
    fn commit(observation: &mut Observation, journal: &[u8]) {
        observation.committed_output =
            Some(output(journal, &values(&declared(observation))).digest());
    }

    /// An honest execution that assumed `CHILD` and a keccak root the executor closed.
    fn honest() -> Observation {
        let journal = b"journal".to_vec();
        let assumptions = [
            assumption(CHILD, Digest::ZERO),
            assumption(KECCAK_ROOT, Digest::new([9; 8])),
        ];
        let claim = ReceiptClaim {
            output: Some(output(&journal, &values(&assumptions[..1]))).into(),
            ..ReceiptClaim::ok(IMAGE, journal.clone())
        };
        Observation {
            exit_code: ExitCode::Halted(0),
            pre_state: IMAGE,
            input: Digest::ZERO,
            committed_output: Some(output(&journal, &values(&assumptions)).digest()),
            journal: Some(journal),
            recorded: assumptions.iter().map(exact).collect(),
            claim,
            stats: Stats::default(),
            stdout: Vec::new(),
            stderr: Vec::new(),
        }
    }

    /// An execution, the image ID it is checked against, and its name. Its children's claims
    /// are `CHILD`.
    type Case = (&'static str, Observation, Digest);

    /// Executions that the checks refuse before the session claim.
    fn refused_records() -> Vec<Case> {
        let mut cases = Vec::new();
        let mut case = |name, observation, image_id| cases.push((name, observation, image_id));
        for exit_code in [
            ExitCode::Halted(1),
            ExitCode::Paused(0),
            ExitCode::SystemSplit,
            ExitCode::SessionLimit,
        ] {
            let observation = Observation {
                exit_code,
                ..honest()
            };
            case("exit code", observation, IMAGE);
        }
        let input = Observation {
            input: Digest::new([4; 8]),
            ..honest()
        };
        case("input", input, IMAGE);
        case("another image", honest(), CHILD);
        let silent = Observation {
            journal: None,
            ..honest()
        };
        case("no journal", silent, IMAGE);
        let running = Observation {
            committed_output: None,
            ..honest()
        };
        case("not terminated", running, IMAGE);

        // The Guest wrote the journal without hashing it into its output.
        let unhashed = Observation {
            committed_output: Some(output(b"", &[]).digest()),
            ..honest()
        };
        case("unhashed output", unhashed, IMAGE);
        // The Guest listed an assumption it never declared to the executor.
        let mut listed = declared(&honest());
        listed.push(assumption(Digest::new([5; 8]), Digest::ZERO));
        let unlisted = Observation {
            committed_output: Some(output(b"journal", &values(&listed)).digest()),
            ..honest()
        };
        case("unlisted assumption", unlisted, IMAGE);

        // A claim of a child, but under another control root.
        let mut foreign = honest();
        let root = assumption(CHILD, Digest::new([6; 8]));
        foreign.recorded[0] = exact(&root);
        foreign.claim.output = Some(output(b"journal", &values(&[root]))).into();
        commit(&mut foreign, b"journal");
        case("foreign control root", foreign, IMAGE);

        // The Guest declares `(root, 0)` for its own keccak root, which the executor matches
        // with the cached `(root, K)` and drops from the session claim.
        let keccak = assumption(KECCAK_ROOT, Digest::new([9; 8]));
        let mut alias = honest();
        alias.recorded = vec![
            Executed {
                declared: assumption(KECCAK_ROOT, Digest::ZERO),
                matched: Some(keccak.clone()),
            },
            exact(&keccak),
        ];
        alias.claim.output = Some(output(b"journal", &[])).into();
        commit(&mut alias, b"journal");
        case("alias", alias.clone(), IMAGE);
        let mut proven = alias;
        proven.recorded = vec![
            Executed {
                declared: keccak.clone(),
                matched: None,
            },
            exact(&keccak),
        ];
        commit(&mut proven, b"journal");
        case("proven receipt", proven, IMAGE);
        cases
    }

    /// Executions whose session claim the checks refuse.
    fn refused_session_claims() -> Vec<Case> {
        let mut cases = Vec::new();
        let mut case = |name, observation| cases.push((name, observation, IMAGE));
        // An executor fault in the session claim: another post state, or another journal.
        let mut post = honest();
        post.claim.post = MaybePruned::Pruned(Digest::new([7; 8]));
        case("post state", post);
        let mut journal = honest();
        journal.claim.output = Some(output(
            b"other",
            &values(&[assumption(CHILD, Digest::ZERO)]),
        ))
        .into();
        case("session journal", journal);

        // Pruned fields of the session claim, and their order against an unresolved assumption.
        let pruned = MaybePruned::<Assumption>::Pruned(Digest::new([8; 8]));
        let unresolved: MaybePruned<Assumption> =
            assumption(Digest::new([10; 8]), Digest::ZERO).into();
        for (name, claim_output) in [
            ("pruned output", MaybePruned::Pruned(Digest::new([11; 8]))),
            ("no output", MaybePruned::Value(None)),
            (
                "pruned assumptions",
                Some(Output {
                    journal: MaybePruned::Pruned(to_risc0(journal_digest(b"journal"))),
                    assumptions: MaybePruned::Pruned(Digest::new([12; 8])),
                })
                .into(),
            ),
            (
                "pruned assumption",
                Some(output(b"journal", &[pruned.clone(), unresolved.clone()])).into(),
            ),
            (
                "unresolved before pruned",
                Some(output(b"journal", &[unresolved.clone(), pruned.clone()])).into(),
            ),
        ] {
            let mut observation = honest();
            observation.claim.output = claim_output;
            case(name, observation);
        }
        cases
    }

    #[test]
    fn the_core_decides_as_the_checks_on_the_executors_types() {
        let resolved = BTreeSet::from([CHILD]);
        let cases = [
            vec![("honest", honest(), IMAGE)],
            refused_records(),
            refused_session_claims(),
        ];
        let mut accepted = 0;
        for (name, observation, image_id) in cases.concat() {
            let expected = reference::check(&observation, image_id, &resolved)
                .map(|checked| (from_risc0(checked.claim_digest), checked.closed))
                .map_err(|error| error.to_string());
            let actual = zkvm_tee_risc0_core::check(
                &observed(observation),
                from_risc0(image_id),
                &resolved.iter().copied().map(from_risc0).collect(),
            )
            .map(|checked| (checked.claim_digest, checked.closed))
            .map_err(|error| error.to_string());
            assert_eq!(actual, expected, "{name}");
            accepted += usize::from(actual.is_ok());
        }
        assert_eq!(accepted, 1, "only the honest execution is accepted");
    }

    #[test]
    fn the_report_is_the_executions_in_the_cores_types() {
        let observed = observed(honest());
        assert_eq!(observed.exit_code, zkvm_tee_risc0_core::ExitCode::Halted(0));
        assert_eq!(observed.pre_state, from_risc0(IMAGE));
        let output = observed.output.unwrap();
        assert_eq!(output.journal_digest(), journal_digest(b"journal"));
        assert_eq!(Some(output.digest()), observed.committed_output);
        assert_eq!(output.into_journal(), b"journal");
        assert_eq!(observed.recorded.len(), 2);
        let session = observed.session.unwrap();
        assert_eq!(
            session.assumptions,
            [Some(super::Assumption {
                claim: from_risc0(CHILD),
                control_root: zkvm_tee_types::Digest::ZERO,
            })]
        );
        assert_eq!(
            session.unconditional,
            from_risc0(ReceiptClaim::ok(IMAGE, b"journal".to_vec()).digest())
        );
    }

    #[test]
    fn exit_codes_keep_their_names() {
        for (exit_code, name) in [
            (ExitCode::Halted(0), "Halted(0)"),
            (ExitCode::Halted(7), "Halted(7)"),
            (ExitCode::Paused(3), "Paused(3)"),
            (ExitCode::SystemSplit, "SystemSplit"),
            (ExitCode::SessionLimit, "SessionLimit"),
        ] {
            assert_eq!(format!("{exit_code:?}"), name);
            assert_eq!(format!("{:?}", super::exit_code(exit_code)), name);
        }
    }
}
