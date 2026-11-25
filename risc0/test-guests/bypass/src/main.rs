//! Guest that builds its output outside `risc0_zkvm::guest::env`, for the enclave's output check.
//!
//! The circuit proves the output digest a Guest writes when it halts. The executor rebuilds the
//! session output from the journal writes and assumption syscalls it handled. `env` keeps the
//! two equal; modes 1 and 2 do not, while the session claim still looks like `ok(image, journal)`.
//!
//! Input: `mode8 || tail`.
//! - 0: `env::commit_slice(tail)`. Honest control.
//! - 1: raw `sys_write(JOURNAL, tail)`. The executor records `tail`; the committed journal is empty.
//! - 2: `tail = claim32 || journal`. Commits `journal`, then halts with an output that also lists
//!   `Assumption { claim, 0 }`, without the assumption syscall.
#![no_main]
use risc0_zkvm::{
    Assumption, Assumptions, Digest, MaybePruned, Output,
    guest::env,
    sha::{Digestible, Impl, Sha256},
};
use risc0_zkvm_platform::{
    fileno,
    syscall::{sys_halt, sys_write},
};
use std::io::Read;
risc0_zkvm::guest::entry!(main);

#[allow(unsafe_code)]
fn write_journal_unhashed(bytes: &[u8]) {
    // SAFETY: `bytes` is a live, initialized slice for the duration of the call.
    unsafe { sys_write(fileno::JOURNAL, bytes.as_ptr(), bytes.len()) };
}

fn main() {
    let mut input = Vec::new();
    env::stdin().read_to_end(&mut input).expect("bypass input");
    let (mode, tail) = input.split_first().expect("mode");
    match mode {
        0 => env::commit_slice(tail),
        1 => write_journal_unhashed(tail),
        2 => {
            let (claim, journal) = tail.split_at(32);
            env::commit_slice(journal);
            let assumption = Assumption {
                claim: Digest::try_from(claim).expect("claim"),
                control_root: Digest::ZERO,
            };
            let output = Output {
                journal: MaybePruned::Pruned(*Impl::hash_bytes(journal)),
                assumptions: MaybePruned::Value(Assumptions(vec![assumption.into()])),
            };
            let words: [u32; 8] = output.digest().into();
            sys_halt(0, &raw const words);
        }
        _ => panic!("unknown bypass mode"),
    }
}
