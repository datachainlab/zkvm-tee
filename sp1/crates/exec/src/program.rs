//! Parsing programs, and deriving their verifying keys (feature `engine`).
#[cfg(feature = "engine")]
use std::sync::Arc;
use zkvm_tee_exec_commons::loadable_bytes;
#[cfg(feature = "engine")]
use zkvm_tee_sp1_core::Program;
use zkvm_tee_sp1_core::ProgramError;

/// Parse an SP1 ELF as the executor and the setup take it, after checking its loadable size,
/// and refuse untrusted programs. The coordinator derives the verifying key from this parse and
/// a worker executes its own parse of the same bytes with the same code.
/// # Errors
/// See [`ProgramError`].
pub fn parse(elf: &[u8], max_image_bytes: u64) -> Result<sp1_core_executor::Program, ProgramError> {
    let bytes = loadable_bytes(elf).map_err(ProgramError::Binary)?;
    if bytes > max_image_bytes {
        return Err(ProgramError::ImageSize {
            bytes,
            max: max_image_bytes,
        });
    }
    let program = sp1_core_executor::Program::from(elf)
        .map_err(|error| ProgramError::Binary(format!("{error:#}")))?;
    if program.enable_untrusted_programs {
        return Err(ProgramError::Untrusted);
    }
    Ok(program)
}

/// Derives verifying keys as SP1's core prover does in its setup, without proving: the
/// preprocessed traces of the program and the machine's fixed tables, committed with the core
/// PCS. `CORE_LOG_STACKING_HEIGHT` and `CORE_MAX_LOG_ROW_COUNT` are `sp1-prover`'s; with
/// `core_fri_config()` they are the whole core verifier configuration, so the enclave needs
/// neither `sp1-prover` nor its runner.
#[cfg(feature = "engine")]
pub struct CoreSetup {
    prover: CoreProver,
    runtime: tokio::runtime::Runtime,
}

#[cfg(feature = "engine")]
type CoreProver = sp1_hypercube::prover::CpuShardProver<
    sp1_primitives::SP1GlobalContext,
    sp1_hypercube::SP1Pcs<sp1_primitives::SP1GlobalContext>,
    sp1_hypercube::prover::SP1InnerPcsProver,
    sp1_core_machine::riscv::RiscvAir<sp1_primitives::SP1Field>,
>;

#[cfg(feature = "engine")]
const CORE_LOG_STACKING_HEIGHT: u32 = 21;
#[cfg(feature = "engine")]
const CORE_MAX_LOG_ROW_COUNT: usize = 22;

#[cfg(feature = "engine")]
impl CoreSetup {
    /// # Errors
    /// The runtime for the setup cannot start.
    pub fn new() -> std::io::Result<Self> {
        let verifier = sp1_hypercube::ShardVerifier::from_basefold_parameters(
            sp1_primitives::fri_params::core_fri_config(),
            CORE_LOG_STACKING_HEIGHT,
            CORE_MAX_LOG_ROW_COUNT,
            sp1_core_machine::riscv::RiscvAir::machine(),
        );
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()?;
        Ok(Self {
            prover: sp1_hypercube::prover::CpuShardProver::new(verifier),
            runtime,
        })
    }

    /// Parse `elf` and derive its verifying key's digest words (`vk.hash_u32()`).
    /// # Errors
    /// See [`parse`].
    pub fn vk_words(&self, elf: &[u8], max_image_bytes: u64) -> Result<[u32; 8], ProgramError> {
        use sp1_hypercube::{HashableKey, prover::AirProver};
        let program = Arc::new(parse(elf, max_image_bytes)?);
        let (_, vk) = self.runtime.block_on(AirProver::setup(
            &self.prover,
            program,
            sp1_hypercube::prover::ProverSemaphore::new(1),
        ));
        Ok(vk.hash_u32())
    }
}

/// Parse `elf` and derive its verifying key: the program as the engine makes it.
/// # Errors
/// See [`parse`] and [`Program::new`].
#[cfg(feature = "engine")]
pub fn load_program(
    elf: &[u8],
    max_image_bytes: u64,
    setup: &CoreSetup,
) -> Result<Program, ProgramError> {
    Program::new(elf, setup.vk_words(elf, max_image_bytes)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PT_LOAD: u32 = 1;

    /// A 64-bit RISC-V executable whose only `PT_LOAD` segment has `p_memsz = memsz`.
    fn elf(memsz: u64) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"\x7fELF");
        out.extend_from_slice(&[2, 1, 1, 0]); // ELFCLASS64, little-endian, version 1, SysV
        out.extend_from_slice(&[0; 8]);
        out.extend_from_slice(&2_u16.to_le_bytes()); // ET_EXEC
        out.extend_from_slice(&243_u16.to_le_bytes()); // EM_RISCV
        out.extend_from_slice(&1_u32.to_le_bytes());
        out.extend_from_slice(&0x1_0000_u64.to_le_bytes()); // entry
        out.extend_from_slice(&64_u64.to_le_bytes()); // phoff
        out.extend_from_slice(&0_u64.to_le_bytes()); // shoff
        out.extend_from_slice(&0_u32.to_le_bytes()); // flags
        out.extend_from_slice(&64_u16.to_le_bytes()); // ehsize
        out.extend_from_slice(&56_u16.to_le_bytes()); // phentsize
        out.extend_from_slice(&1_u16.to_le_bytes()); // phnum
        out.extend_from_slice(&[0; 6]); // shentsize, shnum, shstrndx
        out.extend_from_slice(&PT_LOAD.to_le_bytes());
        out.extend_from_slice(&5_u32.to_le_bytes()); // PF_R | PF_X
        for word in [0, 0x1_0000, 0x1_0000, 0, memsz, 4] {
            out.extend_from_slice(&u64::to_le_bytes(word));
        }
        out
    }

    #[test]
    fn rejects_images_over_the_limit_before_loading_them() {
        let huge = elf(1 << 39);
        assert_eq!(
            parse(&huge, 256 << 20).err(),
            Some(ProgramError::ImageSize {
                bytes: 1 << 39,
                max: 256 << 20
            })
        );
        assert!(matches!(
            parse(b"not a program", 256 << 20),
            Err(ProgramError::Binary(_))
        ));
    }
}
