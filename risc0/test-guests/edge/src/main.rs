//! Adversarial differential cases, separate from the original test Guests to retain their IDs.
//!
//! Input: `mode8 || tail`.
//! - 0: pairs of little-endian `a32 || b32`; commit 15 RV32IM results per pair (see `arithmetic`).
//! - 1: no tail; aligned loads/stores at two 4 KiB page boundaries, including sign extension.
//! - 2: `variant8 || journal`; manually halt with correct output (0), another journal digest (1),
//!   zero output (2), or a correct output with user exit code 1 (3).
//! - 3: `api8 || count32be || count * (claim32 || control_root32)`; call `verify_assumption` (0)
//!   or `verify_assumption2` (1), then commit `assumptions`.
//! - 4: `length32be`; commit accelerated keccak256 of bytes `i % 251`.
//! - 5: `iterations32be`; start at zero, repeatedly multiply by 1664525 and add 1013904223
//!   modulo 2^32, then commit the little-endian result. The loop cannot be optimized away.
//! - 6: `lhs || rhs || modulus`, eight little-endian words each; commit the eight words of
//!   `risc0_bigint2::field::modsub_256`, the library's modular subtraction on the bigint2 ecall.
//! - 7: `variant8`; make the Poseidon2 ecall on the field elements `0..16` with addresses in
//!   bytes, as the circuit reads them, and commit the eight words of the digest: one block (0),
//!   a count of zero (1), a reserved bit in the count register (2), or an input address that is
//!   not word aligned (3).
#![no_main]

use risc0_zkvm::{
    Assumptions, Digest, MaybePruned, Output,
    guest::env,
    sha::{Digestible, Impl, Sha256},
};
use risc0_zkvm_platform::{
    fileno,
    syscall::{sys_halt, sys_write},
};
use std::{hint::black_box, io::Read};
use tiny_keccak::{Hasher, Keccak};

risc0_zkvm::guest::entry!(main);

fn u32_be(bytes: &[u8]) -> u32 {
    u32::from_be_bytes(bytes.try_into().expect("one big-endian u32"))
}

fn words(values: &[u32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

/// Use the actual instruction, including ISA-defined zero-divisor and signed-overflow behavior.
#[cfg(target_arch = "riscv32")]
#[allow(unsafe_code)]
fn arithmetic_pair(a: u32, b: u32) -> [u32; 15] {
    macro_rules! instruction {
        ($name:literal) => {{
            let result: u32;
            // SAFETY: Register-only RV32IM instructions have no memory access or stack effects.
            // All input bit patterns, including division by zero and signed overflow, are defined.
            unsafe {
                core::arch::asm!(
                    concat!($name, " {result}, {a}, {b}"),
                    result = lateout(reg) result,
                    a = in(reg) a,
                    b = in(reg) b,
                    options(pure, nomem, nostack),
                );
            }
            result
        }};
    }
    [
        instruction!("add"),
        instruction!("sub"),
        instruction!("mul"),
        instruction!("mulh"),
        instruction!("mulhsu"),
        instruction!("mulhu"),
        instruction!("div"),
        instruction!("divu"),
        instruction!("rem"),
        instruction!("remu"),
        instruction!("sll"),
        instruction!("srl"),
        instruction!("sra"),
        instruction!("slt"),
        instruction!("sltu"),
    ]
}

#[cfg(not(target_arch = "riscv32"))]
fn arithmetic_pair(_a: u32, _b: u32) -> [u32; 15] {
    panic!("instruction cases require the RISC-V Guest target")
}

fn arithmetic(tail: &[u8]) -> Vec<u8> {
    assert_eq!(tail.len() % 8, 0, "whole operand pairs");
    let mut out = Vec::new();
    for pair in tail.as_chunks::<8>().0 {
        let a = u32::from_le_bytes(pair[..4].try_into().expect("operand a"));
        let b = u32::from_le_bytes(pair[4..].try_into().expect("operand b"));
        out.extend(words(&arithmetic_pair(a, b)));
    }
    out
}

#[cfg(target_arch = "riscv32")]
#[allow(unsafe_code)]
fn memory() -> Vec<u8> {
    #[repr(align(4096))]
    struct Pages([u8; 8192]);

    let mut pages = Box::new(Pages([0; 8192]));
    let base = pages.0.as_mut_ptr();
    // SAFETY: These pointers remain within the live, initialized allocation. The allocation is
    // 4096-byte aligned, and the first two offsets are word aligned. No references alias the
    // bytes while assembly accesses them. All access widths below stay inside the allocation.
    let (left, right, last) = unsafe { (base.add(4092), base.add(4096), base.add(8191)) };
    // SAFETY: The two words and final byte are writable, properly aligned and in bounds. Assembly
    // declares its memory effects (no nomem/readonly), so the compiler cannot reorder accesses.
    unsafe {
        core::arch::asm!(
            "sw {a}, 0({left})",
            "sw {b}, 0({right})",
            "sb {c}, 0({last})",
            a = in(reg) 0x80ff_7f01_u32,
            b = in(reg) 0x7f01_80ff_u32,
            c = in(reg) 0x80_u32,
            left = in(reg) left,
            right = in(reg) right,
            last = in(reg) last,
            options(nostack),
        );
    }
    macro_rules! load {
        ($op:literal, $offset:literal, $ptr:expr) => {{
            let result: u32;
            // SAFETY: The fixed offsets and widths below read initialized bytes of `pages`.
            // Halfword and word addresses are aligned, and assembly does not modify memory.
            unsafe {
                core::arch::asm!(
                    concat!($op, " {result}, ", $offset, "({ptr})"),
                    result = lateout(reg) result,
                    ptr = in(reg) $ptr,
                    options(readonly, nostack),
                );
            }
            result
        }};
    }
    let mut out = words(&[
        load!("lb", "3", left),
        load!("lbu", "3", left),
        load!("lh", "2", left),
        load!("lhu", "2", left),
        load!("lh", "0", right),
        load!("lhu", "0", right),
        load!("lw", "0", left),
        load!("lw", "0", right),
        load!("lb", "0", last),
        load!("lbu", "0", last),
    ]);
    // SAFETY: The halfword stores are aligned at offsets 4094 and 4096 of the live allocation.
    // Both remain in bounds and do not alias any Rust reference.
    unsafe {
        core::arch::asm!(
            "sh {a}, 2({left})",
            "sh {b}, 0({right})",
            a = in(reg) 0xff80_u32,
            b = in(reg) 0x8001_u32,
            left = in(reg) left,
            right = in(reg) right,
            options(nostack),
        );
    }
    out.extend(words(&[load!("lw", "0", left), load!("lw", "0", right)]));
    out
}

#[cfg(not(target_arch = "riscv32"))]
fn memory() -> Vec<u8> {
    panic!("memory instruction cases require the RISC-V Guest target")
}

#[allow(unsafe_code)]
fn manual_halt(tail: &[u8]) -> ! {
    let (variant, journal) = tail.split_first().expect("halt variant");
    assert!(*variant <= 3, "known halt variant");
    // SAFETY: `journal` stays live and initialized for the entire syscall.
    unsafe { sys_write(fileno::JOURNAL, journal.as_ptr(), journal.len()) };
    let committed_journal = if *variant == 1 {
        b"different-journal".as_slice()
    } else {
        journal
    };
    let output = Output {
        journal: MaybePruned::Pruned(*Impl::hash_bytes(committed_journal)),
        assumptions: Assumptions(Vec::new()).into(),
    };
    let digest = if *variant == 2 {
        Digest::ZERO
    } else {
        output.digest()
    };
    let digest_words: [u32; 8] = digest.into();
    sys_halt(u8::from(*variant == 3), &raw const digest_words)
}

fn assumptions(tail: &[u8]) -> Vec<u8> {
    let (api, rest) = tail.split_first().expect("assumption API");
    let (count, entries) = rest.split_at(4);
    let count = usize::try_from(u32_be(count)).expect("assumption count");
    assert_eq!(entries.len(), count.checked_mul(64).expect("entry bytes"));
    for entry in entries.as_chunks::<64>().0 {
        let claim = Digest::try_from(&entry[..32]).expect("claim digest");
        let control_root = Digest::try_from(&entry[32..]).expect("control root");
        match api {
            0 => env::verify_assumption(claim, control_root).expect("matched assumption"),
            1 => env::verify_assumption2(claim, control_root).expect("recorded assumption"),
            _ => panic!("unknown assumption API"),
        }
    }
    b"assumptions".to_vec()
}

fn keccak(tail: &[u8]) -> Vec<u8> {
    let len = usize::try_from(u32_be(tail)).expect("keccak length");
    let input: Vec<u8> = (0..len)
        .map(|i| u8::try_from(i % 251).expect("pattern byte"))
        .collect();
    let mut hasher = Keccak::v256();
    hasher.update(&input);
    let mut output = [0_u8; 32];
    hasher.finalize(&mut output);
    output.to_vec()
}

fn segmented(tail: &[u8]) -> Vec<u8> {
    let mut value = 0_u32;
    for _ in 0..u32_be(tail) {
        value = black_box(value.wrapping_mul(1_664_525).wrapping_add(1_013_904_223));
    }
    words(&[value])
}

fn modsub(tail: &[u8]) -> Vec<u8> {
    assert_eq!(tail.len(), 96, "three operands of eight words");
    let operand = |index: usize| -> [u32; 8] {
        core::array::from_fn(|word| {
            let at = 32 * index + 4 * word;
            u32::from_le_bytes(tail[at..at + 4].try_into().expect("operand word"))
        })
    };
    let mut result = [0_u32; 8];
    risc0_bigint2::field::modsub_256(&operand(0), &operand(1), &operand(2), &mut result);
    words(&result)
}

/// The ecall itself, not `sys_poseidon2`: the Guest library of RISC Zero v3.1.0 passes the
/// addresses in words, which that version's circuit does not read.
#[cfg(target_arch = "riscv32")]
#[allow(unsafe_code)]
fn poseidon2(tail: &[u8]) -> Vec<u8> {
    const IS_ELEM: u32 = 0x8000_0000;
    const RESERVED: u32 = 0x0001_0000;
    let [variant] = tail else {
        panic!("one Poseidon2 variant")
    };
    let elements: [u32; 16] = core::array::from_fn(|i| u32::try_from(i).expect("element"));
    let mut digest = [0_u32; 8];
    let address = |pointer: *const u32| u32::try_from(pointer as usize).expect("Guest address");
    let input = address(elements.as_ptr());
    let (input, count) = match variant {
        0 => (input, IS_ELEM | 1),
        1 => (input, IS_ELEM),
        2 => (input, IS_ELEM | RESERVED | 1),
        3 => (input + 1, IS_ELEM | 1),
        _ => panic!("unknown Poseidon2 variant"),
    };
    // SAFETY: `elements` and `digest` are live, word aligned and as long as the call reads and
    // writes: sixteen words in, eight out, and no state. The kernel keeps the registers. The
    // assembly declares its memory effects (no nomem/readonly), and the digest is read back
    // through its pointer.
    unsafe {
        core::arch::asm!(
            "ecall",
            in("t0") risc0_zkvm_platform::syscall::ecall::POSEIDON2,
            in("a0") 0_u32,
            in("a1") input,
            in("a2") address(digest.as_mut_ptr()),
            in("a3") count,
        );
        words(&(&raw const digest).read_volatile())
    }
}

#[cfg(not(target_arch = "riscv32"))]
fn poseidon2(_tail: &[u8]) -> Vec<u8> {
    panic!("the Poseidon2 ecall requires the RISC-V Guest target")
}

fn main() {
    let mut input = Vec::new();
    env::stdin().read_to_end(&mut input).expect("edge input");
    let (mode, tail) = input.split_first().expect("edge mode");
    let journal = match mode {
        0 => arithmetic(tail),
        1 => {
            assert!(tail.is_empty(), "memory mode has no arguments");
            memory()
        }
        2 => manual_halt(tail),
        3 => assumptions(tail),
        4 => keccak(tail),
        5 => segmented(tail),
        6 => modsub(tail),
        7 => poseidon2(tail),
        _ => panic!("unknown edge mode"),
    };
    env::commit_slice(&journal);
}
