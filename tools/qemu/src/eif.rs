//! An enclave image file: the parts that a boot takes, and what the NSM measures of them.
use sha2::{Digest as _, Sha384};
use std::{fs, path::Path};

/// The header's length: the magic, the version, the flags, the default memory and CPUs, a
/// reserved field, the number of sections, 32 section offsets, 32 section sizes, an unused field
/// and a checksum.
const HEADER: usize = 548;
const MAGIC: &[u8] = b".eif";
/// Where the header holds the number of sections, and their offsets after it.
const COUNT_AT: usize = 26;
const OFFSETS_AT: usize = 28;
const MAX_SECTIONS: usize = 32;
/// A section's header: its kind and its flags, of two bytes each, and its size.
const SECTION_HEADER: usize = 12;
const KERNEL: u16 = 1;
const CMDLINE: u16 = 2;
const RAMDISK: u16 = 3;

/// What an EIF boots: its kernel, the kernel's command line, and its ramdisks in their order.
pub struct Eif {
    pub kernel: Vec<u8>,
    pub cmdline: Vec<u8>,
    pub ramdisks: Vec<Vec<u8>>,
}

impl Eif {
    /// # Errors
    /// An unreadable file, or not an EIF of one kernel, one command line and a ramdisk.
    pub fn read(path: &Path) -> Result<Self, String> {
        let bytes = fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
        Self::parse(&bytes).map_err(|error| format!("{}: {error}", path.display()))
    }

    fn parse(bytes: &[u8]) -> Result<Self, &'static str> {
        let header = bytes.get(..HEADER).ok_or("shorter than an EIF's header")?;
        if !header.starts_with(MAGIC) {
            return Err("not an EIF");
        }
        let count = usize::from(u16::from_be_bytes([header[COUNT_AT], header[COUNT_AT + 1]]));
        if count > MAX_SECTIONS {
            return Err("more sections than an EIF's header holds");
        }
        let (mut kernels, mut cmdlines, mut ramdisks) = (Vec::new(), Vec::new(), Vec::new());
        for index in 0..count {
            let offset = number(&header[OFFSETS_AT + 8 * index..])?;
            let section = bytes.get(offset..).ok_or("a section beyond the file")?;
            let head = section.get(..SECTION_HEADER).ok_or("a truncated section")?;
            let size = number(&head[4..])?;
            let data = section[SECTION_HEADER..]
                .get(..size)
                .ok_or("a truncated section")?;
            match u16::from_be_bytes([head[0], head[1]]) {
                KERNEL => kernels.push(data),
                CMDLINE => cmdlines.push(data),
                RAMDISK => ramdisks.push(data.to_vec()),
                _ => {}
            }
        }
        match (kernels.as_slice(), cmdlines.as_slice()) {
            ([kernel], [cmdline]) if !ramdisks.is_empty() => Ok(Self {
                kernel: kernel.to_vec(),
                cmdline: cmdline.to_vec(),
                ramdisks,
            }),
            _ => Err("not one kernel, one command line and a ramdisk"),
        }
    }

    /// PCR0 to PCR2 as the NSM reports them for an enclave that booted this image. Each is a
    /// register of zeros extended with one SHA-384 digest: of the whole image, of the kernel
    /// with its command line and the first ramdisk, and of the other ramdisks.
    #[must_use]
    pub fn pcrs(&self) -> [[u8; 48]; 3] {
        let (mut image, mut bootstrap, mut application) =
            (Sha384::new(), Sha384::new(), Sha384::new());
        for part in [&self.kernel, &self.cmdline] {
            image.update(part);
            bootstrap.update(part);
        }
        for (index, ramdisk) in self.ramdisks.iter().enumerate() {
            image.update(ramdisk);
            if index == 0 {
                bootstrap.update(ramdisk);
            } else {
                application.update(ramdisk);
            }
        }
        [image, bootstrap, application].map(|measured| {
            Sha384::new()
                .chain_update([0_u8; 48])
                .chain_update(measured.finalize())
                .finalize()
                .into()
        })
    }

    /// The ramdisks as the one initrd that a boot loads.
    #[must_use]
    pub fn initrd(&self) -> Vec<u8> {
        self.ramdisks.concat()
    }
}

/// The big-endian number in the first eight bytes.
fn number(bytes: &[u8]) -> Result<usize, &'static str> {
    let bytes: [u8; 8] = bytes
        .get(..8)
        .and_then(|bytes| bytes.try_into().ok())
        .ok_or("a truncated number")?;
    usize::try_from(u64::from_be_bytes(bytes)).map_err(|_| "a number beyond this machine's memory")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section(kind: u16, data: &[u8]) -> Vec<u8> {
        let size = u64::try_from(data.len()).unwrap();
        [
            &kind.to_be_bytes()[..],
            &[0_u8; 2][..],
            &size.to_be_bytes()[..],
            data,
        ]
        .concat()
    }

    fn image(sections: &[Vec<u8>]) -> Vec<u8> {
        let mut image = vec![0; HEADER];
        image[..MAGIC.len()].copy_from_slice(MAGIC);
        let count = u16::try_from(sections.len()).unwrap();
        image[COUNT_AT..COUNT_AT + 2].copy_from_slice(&count.to_be_bytes());
        for (index, section) in sections.iter().enumerate() {
            let at = OFFSETS_AT + 8 * index;
            let offset = u64::try_from(image.len()).unwrap();
            image[at..at + 8].copy_from_slice(&offset.to_be_bytes());
            image.extend(section);
        }
        image
    }

    fn extended(data: &[u8]) -> [u8; 48] {
        Sha384::new()
            .chain_update([0_u8; 48])
            .chain_update(Sha384::digest(data))
            .finalize()
            .into()
    }

    #[test]
    fn parse_extracts_boot_parts_and_their_pcrs() {
        let image = image(&[
            section(KERNEL, b"kernel"),
            section(CMDLINE, b"console=ttyS0"),
            section(RAMDISK, b"init"),
            section(RAMDISK, b"application"),
            section(5, b"{}"),
        ]);
        let eif = Eif::parse(&image).unwrap();
        assert_eq!(eif.kernel, b"kernel");
        assert_eq!(eif.cmdline, b"console=ttyS0");
        assert_eq!(eif.initrd(), b"initapplication");
        assert_eq!(
            eif.pcrs(),
            [
                extended(b"kernelconsole=ttyS0initapplication"),
                extended(b"kernelconsole=ttyS0init"),
                extended(b"application"),
            ]
        );
    }

    #[test]
    fn other_files_are_refused() {
        let whole = image(&[
            section(KERNEL, b"kernel"),
            section(CMDLINE, b"console=ttyS0"),
            section(RAMDISK, b"init"),
        ]);
        assert!(Eif::parse(&whole).is_ok());
        assert!(Eif::parse(&whole[..whole.len() - 1]).is_err());
        assert!(Eif::parse(&whole[..HEADER - 1]).is_err());
        let mut other = whole.clone();
        other[0] = b'!';
        assert!(Eif::parse(&other).is_err());
        let without_ramdisk = image(&[section(KERNEL, b"kernel"), section(CMDLINE, b"")]);
        assert!(Eif::parse(&without_ramdisk).is_err());
        let two_kernels = image(&[
            section(KERNEL, b"kernel"),
            section(KERNEL, b"kernel"),
            section(CMDLINE, b""),
            section(RAMDISK, b"init"),
        ]);
        assert!(Eif::parse(&two_kernels).is_err());
    }
}
