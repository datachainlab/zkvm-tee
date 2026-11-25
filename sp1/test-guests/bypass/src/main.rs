//! Executions that no complete SP1 proof of exit code 0 shows as their output. The first input
//! byte selects one; the rest of the first input buffer is the message.
//!
//! 0. Honest: commits the message.
//! 1. Commits the message, then panics: `sys_panic` halts with exit code 1.
//! 2. Commits the message, then writes to the public-values descriptor without the hasher.
//! 3. Commits the message, then commits more inside `unconstrained!`, which the executor rolls
//!    back except for the public-values stream.
//! 4. Commits the message, then commits word 0 of the digest again with another value.
//! 5. Commits the digest of empty public values word by word and halts without committing the
//!    deferred-proofs digest.
//! 6. Loops without reading memory.
#![no_main]
sp1_zkvm::entrypoint!(main);

/// SHA-256 of the empty string.
const EMPTY_SHA256: [u8; 32] = [
    0xe3, 0xb0, 0xc4, 0x42, 0x98, 0xfc, 0x1c, 0x14, 0x9a, 0xfb, 0xf4, 0xc8, 0x99, 0x6f, 0xb9, 0x24,
    0x27, 0xae, 0x41, 0xe4, 0x64, 0x9b, 0x93, 0x4c, 0xa4, 0x95, 0x99, 0x1b, 0x78, 0x52, 0xb8, 0x55,
];

/// `ecall` with `t0 = code`, `a0` and `a1`, on the zkVM.
#[cfg(target_os = "zkvm")]
fn ecall(code: u32, a0: u64, a1: u64) {
    unsafe {
        core::arch::asm!("ecall", in("t0") code, in("a0") a0, in("a1") a1);
    }
}

#[cfg(not(target_os = "zkvm"))]
fn ecall(_: u32, _: u64, _: u64) {
    unimplemented!("only on the zkVM");
}

/// `WRITE(fd, bytes)`: `a2` holds the length.
#[cfg(target_os = "zkvm")]
fn write(fd: u32, bytes: &[u8]) {
    unsafe {
        core::arch::asm!(
            "ecall",
            in("t0") sp1_zkvm::syscalls::WRITE,
            in("a0") fd,
            in("a1") bytes.as_ptr(),
            in("a2") bytes.len(),
        );
    }
}

#[cfg(not(target_os = "zkvm"))]
fn write(_: u32, _: &[u8]) {
    unimplemented!("only on the zkVM");
}

fn main() {
    let input = sp1_zkvm::io::read_vec();
    let (mode, message) = input.split_first().expect("a mode byte");
    match mode {
        0 => sp1_zkvm::io::commit_slice(message),
        1 => {
            sp1_zkvm::io::commit_slice(message);
            panic!("the Guest gives up");
        }
        2 => {
            sp1_zkvm::io::commit_slice(message);
            write(sp1_zkvm::io::FD_PUBLIC_VALUES, b"forged");
        }
        3 => {
            sp1_zkvm::io::commit_slice(message);
            sp1_zkvm::lib::unconstrained! {
                sp1_zkvm::io::commit_slice(b"forged");
            }
        }
        4 => {
            sp1_zkvm::io::commit_slice(message);
            ecall(sp1_zkvm::syscalls::COMMIT, 0, 0xdead_beef);
        }
        5 => {
            for (index, word) in (0_u64..).zip(EMPTY_SHA256.as_chunks::<4>().0) {
                let word = u32::from_le_bytes(*word);
                ecall(sp1_zkvm::syscalls::COMMIT, index, u64::from(word));
            }
            ecall(sp1_zkvm::syscalls::HALT, 0, 0);
            unreachable!("halted");
        }
        6 => loop {
            core::hint::black_box(());
        },
        _ => panic!("unknown mode"),
    }
}
