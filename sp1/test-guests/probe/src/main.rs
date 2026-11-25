//! The executor's memory, as the zkvm-tee tests exercise it. One input buffer, `mode8 || count64`
//! with a big-endian count; the public values are `count64`.
//!
//! 0. `fill`: writes every word of `count` bytes of fresh heap. The executor counts each word
//!    against the Guest memory bound.
//! 1. `scatter`: writes one word in each of `count` fresh 2 MiB regions. The executor counts one
//!    word per region against the bound, but holds a page of its own for each region.
#![no_main]
sp1_zkvm::entrypoint!(main);

/// The Guest memory that one page of SP1's portable executor covers: 2^18 words.
const REGION: usize = 2 << 20;

fn fill(bytes: usize) {
    let mut memory: Vec<u64> = Vec::with_capacity(bytes / 8);
    memory.resize(bytes / 8, u64::MAX);
    core::hint::black_box(&memory);
}

#[allow(unsafe_code)]
fn scatter(regions: usize) {
    let mut memory: Vec<u8> = Vec::with_capacity(regions.checked_mul(REGION).expect("regions"));
    let base = memory.as_mut_ptr();
    for region in 0..regions {
        // SAFETY: within the allocation, which nothing reads.
        unsafe { base.add(region * REGION).write_volatile(1) };
    }
    core::hint::black_box(&memory);
}

fn main() {
    let input = sp1_zkvm::io::read_vec();
    let (mode, count) = input.split_first().expect("a mode byte");
    let count: [u8; 8] = count.try_into().expect("a count of 8 bytes");
    let value = usize::try_from(u64::from_be_bytes(count)).expect("a count of the word size");
    match mode {
        0 => fill(value),
        1 => scatter(value),
        _ => panic!("unknown mode {mode}"),
    }
    sp1_zkvm::io::commit_slice(&count);
}
