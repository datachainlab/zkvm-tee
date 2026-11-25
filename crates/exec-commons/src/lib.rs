//! Small execution mechanisms shared by zkVM engines, without their execution or claim rules.
mod cache;
#[cfg(feature = "elf")]
mod elf;
#[cfg(feature = "validation")]
pub mod validation;

pub use cache::ProgramCache;
#[cfg(feature = "elf")]
pub use elf::loadable_bytes;
#[cfg(feature = "validation")]
pub use validation::RequestError;
