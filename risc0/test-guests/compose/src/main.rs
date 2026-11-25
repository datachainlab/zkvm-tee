//! Composition Guest: requests `ok` claims of other executions with `env::verify`.
//!
//! Input (big-endian): `mode8 || count16 || count * (image32 || len32 || journal) || tail`.
//! Every requirement is requested with `env::verify`. The journal is
//! `count16 || count * (image32 || sha256(journal)32)`.
//!
//! Modes 1 and 2 are negative controls for the enclave rules. Execution itself succeeds:
//! - 1: `tail = claim32`; also records `verify_assumption2(claim, 0)`, which is never looked up.
//! - 2: `tail = code8`; halts with that user exit code after committing.
#![no_main]
use risc0_zkvm::{
    Digest,
    guest::env,
    sha::{Impl, Sha256},
};
use std::io::Read;
risc0_zkvm::guest::entry!(main);

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        assert!(self.0.len() >= n, "truncated compose input");
        let (head, tail) = self.0.split_at(n);
        self.0 = tail;
        head
    }

    fn u32(&mut self) -> u32 {
        u32::from_be_bytes(self.take(4).try_into().expect("u32"))
    }
}

fn main() {
    let mut input = Vec::new();
    env::stdin().read_to_end(&mut input).expect("compose input");
    let mut r = Reader(&input);
    let mode = r.take(1)[0];
    let count = u16::from_be_bytes(r.take(2).try_into().expect("count"));
    let mut journal = count.to_be_bytes().to_vec();
    for _ in 0..count {
        let image: [u8; 32] = r.take(32).try_into().expect("image");
        let len = usize::try_from(r.u32()).expect("length");
        let child = r.take(len);
        env::verify(Digest::from(image), child).expect("child assumption");
        journal.extend_from_slice(&image);
        journal.extend_from_slice(Impl::hash_bytes(child).as_bytes());
    }
    let exit = match mode {
        0 => None,
        1 => {
            let claim: [u8; 32] = r.take(32).try_into().expect("claim");
            env::verify_assumption2(Digest::from(claim), Digest::ZERO).expect("infallible");
            None
        }
        2 => Some(r.take(1)[0]),
        _ => panic!("unknown compose mode"),
    };
    assert!(r.0.is_empty(), "trailing compose input");
    env::commit_slice(&journal);
    if let Some(code) = exit {
        env::exit(code);
    }
}
