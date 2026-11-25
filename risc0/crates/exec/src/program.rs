//! Programs and their image IDs.
use crate::from_risc0;
use risc0_binfmt::ProgramBinary;
use risc0_zkos_v1compat::V1COMPAT_ELF;
use zkvm_tee_exec_commons::loadable_bytes;
use zkvm_tee_risc0_core::{Program, ProgramError};

const ELF_MAGIC: &[u8] = b"\x7fELF";

/// Load a `ProgramBinary` (`R0BF`), or a user ELF wrapped in the v1compat kernel, and compute
/// its image ID. The image size is checked from the ELF headers first: the loader builds the
/// image word by word, so an unchecked `p_memsz` could cost gigabytes.
///
/// The kernel must be this build's v1compat kernel, the supported one. The image ID covers the
/// kernel, so another kernel would not forge a claim. zkvm-tee does not rely on the kernel to keep
/// a program out of machine mode: the executor has to agree with the circuit there as well.
/// # Errors
/// Rejects undecodable programs, other kernels and images over `max_image_bytes`.
pub fn load_program(blob: &[u8], max_image_bytes: u64) -> Result<Program, ProgramError> {
    let binary = if blob.starts_with(ELF_MAGIC) {
        ProgramBinary::new(blob, V1COMPAT_ELF).encode()
    } else {
        blob.to_vec()
    };
    let decoded = ProgramBinary::decode(&binary)
        .map_err(|error| ProgramError::Binary(format!("{error:#}")))?;
    if decoded.kernel_elf != V1COMPAT_ELF {
        return Err(ProgramError::Kernel);
    }
    let bytes = loadable_bytes(decoded.user_elf)
        .map_err(ProgramError::Binary)?
        .saturating_add(loadable_bytes(decoded.kernel_elf).map_err(ProgramError::Binary)?);
    if bytes > max_image_bytes {
        return Err(ProgramError::ImageSize {
            bytes,
            max: max_image_bytes,
        });
    }
    let image_id = decoded
        .compute_image_id()
        .map_err(|error| ProgramError::Binary(format!("{error:#}")))?;
    Ok(Program {
        binary,
        image_id: from_risc0(image_id),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PT_LOAD: u32 = 1;

    /// A 32-bit RISC-V executable whose only `PT_LOAD` segment has `p_memsz = memsz`.
    fn elf(memsz: u32) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(b"\x7fELF");
        out.extend_from_slice(&[1, 1, 1, 0]); // ELFCLASS32, little-endian, version 1, SysV
        out.extend_from_slice(&[0; 8]);
        out.extend_from_slice(&2_u16.to_le_bytes()); // ET_EXEC
        out.extend_from_slice(&243_u16.to_le_bytes()); // EM_RISCV
        out.extend_from_slice(&1_u32.to_le_bytes());
        out.extend_from_slice(&0x1_0000_u32.to_le_bytes()); // entry
        out.extend_from_slice(&52_u32.to_le_bytes()); // phoff
        out.extend_from_slice(&0_u32.to_le_bytes()); // shoff
        out.extend_from_slice(&0_u32.to_le_bytes()); // flags
        out.extend_from_slice(&52_u16.to_le_bytes()); // ehsize
        out.extend_from_slice(&32_u16.to_le_bytes()); // phentsize
        out.extend_from_slice(&1_u16.to_le_bytes()); // phnum
        out.extend_from_slice(&[0; 6]); // shentsize, shnum, shstrndx
        for word in [PT_LOAD, 0, 0x1_0000, 0x1_0000, 0, memsz, 7, 4] {
            out.extend_from_slice(&word.to_le_bytes());
        }
        out
    }

    #[test]
    fn rejects_images_over_the_limit_before_building_them() {
        // 2.75 GiB of zero-initialized memory: within the loader's own bound, far over ours.
        let huge = elf(0xB000_0000);
        assert!(matches!(
            load_program(&huge, 256 << 20),
            Err(ProgramError::ImageSize { bytes, .. }) if bytes >= 0xB000_0000
        ));
        assert!(matches!(
            load_program(b"not a program", 256 << 20),
            Err(ProgramError::Binary(_))
        ));
    }

    #[test]
    fn only_the_v1compat_kernel_is_accepted() {
        let user = elf(0x1000);
        let other_kernel = ProgramBinary::new(&user, &user).encode();
        assert_eq!(
            load_program(&other_kernel, 256 << 20).err(),
            Some(ProgramError::Kernel)
        );
    }
}
