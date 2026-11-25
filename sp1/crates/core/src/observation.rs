//! What an executor reports about one execution, and what bounds it, as the coordinator and a
//! worker exchange them. `check` (feature `engine`) decides whether to accept a report.
use serde::{Deserialize, Serialize};
use serde_bytes::ByteBuf;
use std::{fmt, time::Duration};

/// Everything the executor reports about one execution. Nothing here is trusted until
/// `check` accepts it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Observation {
    /// The exit code the program halted with.
    pub exit_code: u32,
    /// The bytes written to the public-values descriptor, as the executor kept them.
    #[serde(with = "serde_bytes")]
    pub public_values: Vec<u8>,
    /// The executor's own public-values digest: the last value of each `COMMIT` word.
    pub digest_words: [u32; 8],
    /// Every `COMMIT` and `COMMIT_DEFERRED_PROOFS` the program issued, by digest word.
    pub commitments: Commitments,
    pub stats: Stats,
    /// The latest output on the Guest's stdout and stderr, at most 2 KiB each. Not checked.
    pub stdout: String,
    pub stderr: String,
}

/// The commitment syscalls of one execution, word by word.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Commitments {
    /// `COMMIT`: the words of the public-values digest.
    pub public_values: DigestWords,
    /// `COMMIT_DEFERRED_PROOFS`: the words of the deferred-proofs digest.
    pub deferred_proofs: DigestWords,
}

/// What a program committed to the words of one digest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DigestWords {
    pub words: [Word; 8],
    /// The first call with an index outside the digest, and its word.
    pub out_of_range: Option<(u64, u64)>,
}

/// What a program committed to one digest word.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Word {
    /// Never committed.
    #[default]
    Missing,
    /// Committed with this value, once or more.
    Committed(u64),
    /// Committed with two different values (the first two).
    Conflict { first: u64, second: u64 },
}

impl DigestWords {
    /// Record a call that committed `word` to word `index`.
    pub fn record(&mut self, index: u64, word: u64) {
        let Some(slot) = usize::try_from(index)
            .ok()
            .and_then(|i| self.words.get_mut(i))
        else {
            self.out_of_range.get_or_insert((index, word));
            return;
        };
        *slot = match *slot {
            Word::Missing => Word::Committed(word),
            Word::Committed(first) if first == word => Word::Committed(first),
            Word::Committed(first) => Word::Conflict {
                first,
                second: word,
            },
            conflict @ Word::Conflict { .. } => conflict,
        };
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    /// The executor's global clock: instructions outside unconstrained mode.
    pub cycles: u64,
    pub elapsed: Duration,
}

/// Host inputs of one execution: one buffer per `sp1_zkvm::io::read`.
#[derive(Clone, Copy, Debug)]
pub struct NodeInput<'a> {
    pub stdin: &'a [ByteBuf],
}

/// Per-execution limits an executor enforces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bounds {
    /// Loadable bytes of the program, checked again by the executor's own parse.
    pub image_bytes: u64,
    /// Instructions, counting those in unconstrained mode.
    pub instructions: u64,
    /// Bytes of Guest memory.
    pub memory_bytes: u64,
    /// Bytes of public values.
    pub public_values_bytes: usize,
    /// The worker process's data limit, which it sets before it reads its job, so the job does
    /// not carry it. An executor in the calling process cannot set it.
    #[serde(skip)]
    pub data_bytes: Option<u64>,
}

/// The executor failed: an invalid program, a Guest that did not halt, a syscall the executor
/// refused, a panic or an exhausted bound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackendError(pub String);

impl fmt::Display for BackendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for BackendError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest_words_keep_the_first_value_and_the_first_conflict() {
        let mut words = DigestWords::default();
        words.record(0, 5);
        words.record(0, 5);
        words.record(1, 6);
        words.record(1, 7);
        words.record(1, 8);
        words.record(8, 9);
        words.record(u64::MAX, 10);
        assert_eq!(words.words[0], Word::Committed(5));
        assert_eq!(
            words.words[1],
            Word::Conflict {
                first: 6,
                second: 7
            }
        );
        assert_eq!(words.words[2], Word::Missing);
        assert_eq!(words.out_of_range, Some((8, 9)));
    }
}
