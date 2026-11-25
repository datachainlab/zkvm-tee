use ::elf::{ElfBytes, abi::PT_LOAD, endian::LittleEndian};

/// Sum the `p_memsz` of every `PT_LOAD` segment before a loader allocates the memory image.
/// Overflow saturates, so an oversized image cannot wrap below the caller's limit.
/// # Errors
/// The ELF is malformed or has no program headers.
pub fn loadable_bytes(elf: &[u8]) -> Result<u64, String> {
    let file = ElfBytes::<LittleEndian>::minimal_parse(elf).map_err(|error| error.to_string())?;
    let segments = file
        .segments()
        .ok_or_else(|| "ELF without program headers".to_owned())?;
    Ok(segments
        .iter()
        .filter(|segment| segment.p_type == PT_LOAD)
        .fold(0_u64, |total, segment| {
            total.saturating_add(segment.p_memsz)
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn elf(segments: &[(u32, u64)]) -> Vec<u8> {
        let mut bytes = vec![0; 64 + 56 * segments.len()];
        bytes[..7].copy_from_slice(b"\x7fELF\x02\x01\x01");
        bytes[16..18].copy_from_slice(&2_u16.to_le_bytes());
        bytes[18..20].copy_from_slice(&243_u16.to_le_bytes());
        bytes[20..24].copy_from_slice(&1_u32.to_le_bytes());
        let headers = if segments.is_empty() { 0_u64 } else { 64 };
        bytes[32..40].copy_from_slice(&headers.to_le_bytes());
        bytes[52..54].copy_from_slice(&64_u16.to_le_bytes());
        bytes[54..56].copy_from_slice(&56_u16.to_le_bytes());
        bytes[56..58].copy_from_slice(&u16::try_from(segments.len()).unwrap().to_le_bytes());
        let (entries, _) = bytes[64..].as_chunks_mut::<56>();
        for (header, &(kind, size)) in entries.iter_mut().zip(segments) {
            header[..4].copy_from_slice(&kind.to_le_bytes());
            header[40..48].copy_from_slice(&size.to_le_bytes());
        }
        bytes
    }

    #[test]
    fn sums_only_loadable_segments_and_saturates_overflow() {
        assert_eq!(
            loadable_bytes(&elf(&[(PT_LOAD, 7), (0, 99), (PT_LOAD, 11)])),
            Ok(18)
        );
        assert_eq!(
            loadable_bytes(&elf(&[(PT_LOAD, u64::MAX), (PT_LOAD, 1)])),
            Ok(u64::MAX)
        );
        assert_eq!(
            loadable_bytes(&elf(&[])).unwrap_err(),
            "ELF without program headers"
        );
    }
}
