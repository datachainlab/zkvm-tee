//! Programs and their verifying keys.
use std::fmt;
use zkvm_tee_sp1::ProgramVKey;

/// A program as the engine executes it: its ELF, and the verifying key the coordinator derived
/// from the same bytes, in the two forms that name it. Both are of the one digest that
/// [`Program::new`] takes, so a statement and a parent's `verify_sp1_proof` name the same key.
#[derive(Clone)]
pub struct Program {
    elf: Vec<u8>,
    vkey: ProgramVKey,
    vk_words: [u32; 8],
}

impl Program {
    /// The program of `elf`, whose verifying key's digest has the words `vk_words`
    /// (`vk.hash_u32()`).
    /// # Errors
    /// A word is not a `KoalaBear` element, so the words are no key's digest.
    pub fn new(elf: &[u8], vk_words: [u32; 8]) -> Result<Self, ProgramError> {
        let vkey = ProgramVKey::from_words(vk_words).ok_or(ProgramError::KeyWords)?;
        Ok(Self {
            elf: elf.to_vec(),
            vkey,
            vk_words,
        })
    }

    #[must_use]
    pub fn elf(&self) -> &[u8] {
        &self.elf
    }

    /// `programVKey`, as onchain verifiers and receipts name the program.
    #[must_use]
    pub fn vkey(&self) -> ProgramVKey {
        self.vkey
    }

    /// The verifying key's digest words (`vk.hash_u32()`), as a parent's `verify_sp1_proof`
    /// names the program.
    #[must_use]
    pub fn vk_words(&self) -> [u32; 8] {
        self.vk_words
    }
}

impl fmt::Debug for Program {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Program")
            .field("vkey", &self.vkey)
            .field("elf_len", &self.elf.len())
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProgramError {
    /// Not an ELF this executor accepts.
    Binary(String),
    /// The ELF's loadable segments ask for more memory than the limit.
    ImageSize { bytes: u64, max: u64 },
    /// The ELF enables untrusted programs (code the program writes and runs, page protection,
    /// traps), which this engine does not support.
    Untrusted,
    /// The digest words derived for the verifying key are not all `KoalaBear` elements.
    KeyWords,
}

impl fmt::Display for ProgramError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Binary(error) => write!(f, "invalid program: {error}"),
            Self::ImageSize { bytes, max } => {
                write!(f, "program loads {bytes} bytes, more than {max}")
            }
            Self::Untrusted => f.write_str("the program enables untrusted programs"),
            Self::KeyWords => {
                f.write_str("the verifying key's digest words are not field elements")
            }
        }
    }
}

impl std::error::Error for ProgramError {}

#[cfg(test)]
mod tests {
    use super::*;
    use zkvm_tee_sp1::KOALABEAR_PRIME;

    #[test]
    fn packed_program_vkey_round_trips_to_words() {
        let words = [1, 2, 3, 4, 5, 6, 7, KOALABEAR_PRIME - 1];
        let program = Program::new(b"elf", words).unwrap();
        assert_eq!(program.elf(), b"elf");
        assert_eq!(program.vk_words(), words);
        assert_eq!(program.vkey().words(), Some(words));
    }
}
