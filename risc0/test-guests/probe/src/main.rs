//! Probe Guest: the executor features and resource limits that the zkvm-tee tests exercise.
//!
//! Input: `mode8 || tail`, with big-endian integers.
//! - 0 `context`: `tail` is an environment variable name. The journal is
//!   `argc32 || argc * (len32 || arg) || len32 || value`; `len32` is `u32::MAX` and `value` is
//!   empty when the variable is unset.
//! - 1 `output`: writes `tail` to stdout and to stderr. The journal is `len32(tail)`.
//! - 2 `spin`: never halts; only a cycle limit stops it.
//! - 3 `memory`: `tail = pages32`; writes one byte to each of that many fresh 4 KiB pages.
//!   The journal is `pages32`. Paging cycles are not user cycles.
//! - 4 `journal`: `tail = len32`; commits `len` bytes, byte `i` being `i mod 251`.
//! - 5 `integrity`: `tail = exit8 || image32 || journal`; `verify_integrity` of the claim that
//!   `image` halted with `exit` after committing `journal`. The journal is `exit8 || image32`.
//! - 6 `keccak`: `tail = data`; the journal is `keccak256(data)`, computed by the keccak
//!   accelerator in one batch, whose root assumption the executor closes itself.
//! - 7 `alias`: `tail = claim32 || control_root32 || data`; like `keccak`, then
//!   `verify_assumption2(claim, control_root)` and `verify_assumption(claim, 0)`. When
//!   `(claim, control_root)` is the batch's root, the executor matches the declared
//!   `(claim, 0)` with the root and drops it from its session claim, although no receipt
//!   resolves `(claim, 0)` for the prover.
#![no_main]
use risc0_zkvm::{Digest, ExitCode, ReceiptClaim, guest::env};
use risc0_zkvm_platform::syscall::{sys_argc, sys_argv, sys_getenv};
use std::{hint::black_box, io::Read};
use tiny_keccak::{Hasher, Keccak};
risc0_zkvm::guest::entry!(main);

const PAGE: usize = 4096;

fn u32_at(bytes: &[u8]) -> u32 {
    u32::from_be_bytes(bytes.try_into().expect("u32"))
}

fn len32(len: usize) -> [u8; 4] {
    u32::try_from(len).expect("length").to_be_bytes()
}

/// Little-endian words, as the syscalls fill them, back to `len` bytes.
fn bytes(words: &[u32], len: usize) -> Vec<u8> {
    words
        .iter()
        .flat_map(|word| word.to_le_bytes())
        .take(len)
        .collect()
}

#[allow(unsafe_code)]
fn arg(index: usize) -> Vec<u8> {
    // SAFETY: an empty buffer only queries the length.
    let len = unsafe { sys_argv(std::ptr::null_mut(), 0, index) };
    let mut words = vec![0_u32; len.div_ceil(4)];
    // SAFETY: `words` is an aligned, writable buffer of `words.len()` words.
    unsafe { sys_argv(words.as_mut_ptr(), words.len(), index) };
    bytes(&words, len)
}

#[allow(unsafe_code)]
fn var(name: &[u8]) -> Option<Vec<u8>> {
    // The syscall requires an aligned name.
    let mut aligned = vec![0_u32; name.len().div_ceil(4)];
    for (i, byte) in name.iter().enumerate() {
        aligned[i / 4] |= u32::from(*byte) << (8 * (i % 4));
    }
    let name_ptr = aligned.as_ptr().cast::<u8>();
    // SAFETY: an empty buffer only queries the length; `name_ptr` covers `name.len()` bytes.
    let len = unsafe { sys_getenv(std::ptr::null_mut(), 0, name_ptr, name.len()) };
    if len == usize::MAX {
        return None;
    }
    let mut words = vec![0_u32; len.div_ceil(4)];
    // SAFETY: as above, with an aligned, writable buffer of `words.len()` words.
    unsafe { sys_getenv(words.as_mut_ptr(), words.len(), name_ptr, name.len()) };
    Some(bytes(&words, len))
}

fn context(name: &[u8]) -> Vec<u8> {
    let argc = sys_argc();
    let mut journal = len32(argc).to_vec();
    for index in 0..argc {
        let value = arg(index);
        journal.extend_from_slice(&len32(value.len()));
        journal.extend_from_slice(&value);
    }
    match var(name) {
        Some(value) => {
            journal.extend_from_slice(&len32(value.len()));
            journal.extend_from_slice(&value);
        }
        None => journal.extend_from_slice(&u32::MAX.to_be_bytes()),
    }
    journal
}

fn output(tail: &[u8]) -> Vec<u8> {
    use std::io::Write;
    env::stdout().write_all(tail).expect("stdout");
    env::stderr().write_all(tail).expect("stderr");
    len32(tail.len()).to_vec()
}

fn spin() -> ! {
    let mut counter = 0_u64;
    loop {
        counter = black_box(counter.wrapping_add(1));
    }
}

fn memory(tail: &[u8]) -> Vec<u8> {
    let pages = usize::try_from(u32_at(tail)).expect("pages");
    let mut region = vec![0_u8; pages * PAGE];
    for page in 0..pages {
        region[page * PAGE] = 1;
    }
    black_box(&region);
    tail.to_vec()
}

fn journal(tail: &[u8]) -> Vec<u8> {
    let len = usize::try_from(u32_at(tail)).expect("length");
    (0..len)
        .map(|i| u8::try_from(i % 251).expect("byte"))
        .collect()
}

fn integrity(tail: &[u8]) -> Vec<u8> {
    let (exit, rest) = tail.split_first().expect("exit code");
    let (image, journal) = rest.split_at(32);
    let image = Digest::try_from(image).expect("image");
    let claim = ReceiptClaim {
        exit_code: ExitCode::Halted(u32::from(*exit)),
        ..ReceiptClaim::ok(image, journal.to_vec())
    };
    env::verify_integrity(&claim).expect("unconditional claim");
    [&[*exit][..], image.as_bytes()].concat()
}

fn keccak(data: &[u8]) -> Vec<u8> {
    let mut hasher = Keccak::v256();
    hasher.update(data);
    let mut out = [0_u8; 32];
    hasher.finalize(&mut out);
    out.to_vec()
}

fn alias(tail: &[u8]) -> Vec<u8> {
    let (claim, rest) = tail.split_at(32);
    let (control_root, data) = rest.split_at(32);
    let journal = keccak(data);
    let claim = Digest::try_from(claim).expect("claim");
    let control_root = Digest::try_from(control_root).expect("control root");
    env::verify_assumption2(claim, control_root).expect("infallible");
    env::verify_assumption(claim, Digest::ZERO).expect("infallible");
    journal
}

fn main() {
    let mut input = Vec::new();
    env::stdin().read_to_end(&mut input).expect("probe input");
    let (mode, tail) = input.split_first().expect("mode");
    let committed = match mode {
        0 => context(tail),
        1 => output(tail),
        2 => spin(),
        3 => memory(tail),
        4 => journal(tail),
        5 => integrity(tail),
        6 => keccak(tail),
        7 => alias(tail),
        _ => panic!("unknown probe mode"),
    };
    env::commit_slice(&committed);
}
