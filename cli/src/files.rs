//! Files that the command line must not lose: a sealed key, which alone restores an enclave's key,
//! and a generation document, which an enclave returns once. Each is written whole to a new file
//! beside its own, then published under its name, so that a failure leaves no partial file there.
use anyhow::{Context as _, Result, bail, ensure};
use std::{
    fmt, fs,
    io::{self, Write as _},
    os::unix::fs::MetadataExt as _,
    path::{Path, PathBuf},
};

/// The file is published. Syncing the directory makes its name durable.
#[derive(Debug)]
#[must_use = "a file whose directory was not synced may not outlast a crash"]
pub(crate) enum Published {
    Synced,
    Unsynced(anyhow::Error),
}

impl Published {
    pub(crate) fn warn(&self, what: &str, file: &Path) {
        if let Self::Unsynced(error) = self {
            let _ = writeln!(
                io::stderr(),
                "{what} is in {}, and its directory could not be synced ({error:#}): the file \
                 may not outlast a crash of this machine, so copy it elsewhere",
                file.display()
            );
        }
    }
}

/// Whether `a` and `b` name one file, now or once written: the same inode if both exist, else
/// the same path once links and directories are resolved.
pub(crate) fn same_file(a: &Path, b: &Path) -> Result<bool> {
    if let (Ok(a), Ok(b)) = (fs::metadata(a), fs::metadata(b)) {
        return Ok((a.dev(), a.ino()) == (b.dev(), b.ino()));
    }
    Ok(resolved(a)? == resolved(b)?)
}

/// `path` with its symbolic links followed, to a file that need not exist yet, and its directory
/// resolved.
fn resolved(path: &Path) -> Result<PathBuf> {
    let mut path = path.to_path_buf();
    // As many links as the kernel follows in a path.
    for _ in 0..40 {
        let link = fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.is_symlink());
        if !link {
            let name = path
                .file_name()
                .with_context(|| format!("{} names no file", path.display()))?;
            let directory = fs::canonicalize(directory_of(&path))
                .with_context(|| format!("resolve {}", directory_of(&path).display()))?;
            return Ok(directory.join(name));
        }
        let target =
            fs::read_link(&path).with_context(|| format!("read the link {}", path.display()))?;
        path = directory_of(&path).join(target);
    }
    bail!("{}: too many links", path.display())
}

/// Whether something has the name `file`, a link to a missing file included: [`write_new`]
/// cannot write there.
pub(crate) fn taken(file: &Path) -> Result<bool> {
    match fs::symlink_metadata(file) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error).with_context(|| format!("look up {}", file.display())),
    }
}

/// The completed file is kept under its temporary name when publication cannot be confirmed.
#[derive(Debug)]
pub(crate) struct Unconfirmed {
    file: PathBuf,
    temporary: PathBuf,
    different_file: bool,
}

impl fmt::Display for Unconfirmed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (file, temporary) = (self.file.display(), self.temporary.display());
        if self.different_file {
            write!(f, "{file} names a different file. ")?;
        } else {
            write!(f, "could not confirm publication at {file}. ")?;
        }
        write!(
            f,
            "This boot's sealed key is in {temporary}. Give it a permanent name with a hard \
             link to an unused path and back it up. Until then, use {temporary} with --sealed"
        )
    }
}

impl std::error::Error for Unconfirmed {}

/// Publish a sealed key without replacing one written by another boot.
pub(crate) fn write_new(file: &Path, bytes: &[u8]) -> Result<Published> {
    publish_new(
        file,
        bytes,
        |src, dst| fs::hard_link(src, dst),
        sync_directory,
    )
}

fn publish_new(
    file: &Path,
    bytes: &[u8],
    link: impl FnOnce(&Path, &Path) -> io::Result<()>,
    sync: impl FnOnce(&Path) -> Result<()>,
) -> Result<Published> {
    let temporary = written(file, bytes)?;
    // NFS may report an error after making the link, or cache an absent name.
    // Only a positive inode match confirms publication after an error.
    if let Err(error) = link(&temporary, file) {
        let same = same_entry(&temporary, file);
        if same != Some(true) {
            let mut error = anyhow::Error::from(error);
            if let Err(sync_error) = sync(&temporary) {
                error = error.context(format!(
                    "{sync_error:#}. Copy {} to durable storage before a crash",
                    temporary.display()
                ));
            }
            return Err(error.context(Unconfirmed {
                file: file.to_owned(),
                temporary,
                different_file: same == Some(false),
            }));
        }
    }
    let _ = fs::remove_file(&temporary);
    Ok(sync(file).map_or_else(Published::Unsynced, |()| Published::Synced))
}

fn same_entry(a: &Path, b: &Path) -> Option<bool> {
    let a = fs::symlink_metadata(a).ok()?;
    let b = fs::symlink_metadata(b).ok()?;
    Some((a.dev(), a.ino()) == (b.dev(), b.ino()))
}

/// Atomically replace a generation document. A symlink at the destination is replaced.
pub(crate) fn write_replacing(file: &Path, bytes: &[u8]) -> Result<Published> {
    let temporary = written(file, bytes)?;
    if let Err(error) = fs::rename(&temporary, file) {
        let _ = fs::remove_file(&temporary);
        return Err(error).with_context(|| format!("write {}", file.display()));
    }
    Ok(sync_directory(file).map_or_else(Published::Unsynced, |()| Published::Synced))
}

/// A new file beside `file`, with `bytes` on disk.
fn written(file: &Path, bytes: &[u8]) -> Result<PathBuf> {
    ensure!(
        file.file_name().is_some(),
        "{} names no file",
        file.display()
    );
    let pid = std::process::id();
    let mut attempt = 0_u64;
    let (temporary, mut new) = loop {
        let path = file.with_added_extension(format!("{pid}.{attempt}.tmp"));
        match fs::File::create_new(&path) {
            Ok(new) => break (path, new),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => attempt += 1,
            Err(error) => return Err(error).with_context(|| format!("create {}", path.display())),
        }
    };
    if let Err(error) = new.write_all(bytes).and_then(|()| new.sync_all()) {
        let _ = fs::remove_file(&temporary);
        return Err(error).with_context(|| format!("write {}", temporary.display()));
    }
    Ok(temporary)
}

/// Put the directory entry of `file` on disk as well.
fn sync_directory(file: &Path) -> Result<()> {
    let directory = directory_of(file);
    fs::File::open(directory)
        .and_then(|directory| directory.sync_all())
        .with_context(|| format!("sync {}", directory.display()))
}

/// The directory that holds `path`.
fn directory_of(path: &Path) -> &Path {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    /// An empty directory of this test, under the system's temporary directory.
    fn directory(test: &str) -> PathBuf {
        let directory =
            std::env::temp_dir().join(format!("zkvm-tee-files-{}-{test}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(&directory).unwrap();
        directory
    }

    #[test]
    fn a_link_names_the_file_it_leads_to() {
        let directory = directory("same-file");
        let sealed = directory.join("sealed.bin");
        let document = directory.join("generation.cbor");
        // Before either exists: the same path however written, and a link to it.
        assert!(same_file(&sealed, &directory.join(".").join("sealed.bin")).unwrap());
        assert!(!same_file(&sealed, &document).unwrap());
        let ahead = directory.join("ahead");
        symlink("sealed.bin", &ahead).unwrap();
        assert!(same_file(&ahead, &sealed).unwrap());
        // Once they exist: a hard or symbolic link names the same file.
        fs::write(&sealed, b"sealed").unwrap();
        fs::write(&document, b"document").unwrap();
        assert!(!same_file(&sealed, &document).unwrap());
        let hard = directory.join("hard");
        fs::hard_link(&sealed, &hard).unwrap();
        assert!(same_file(&hard, &sealed).unwrap());
        assert!(same_file(&ahead, &sealed).unwrap());
        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn a_link_to_a_missing_file_takes_its_name() {
        let directory = directory("taken");
        let file = directory.join("sealed.bin");
        assert!(!taken(&file).unwrap());
        let link = directory.join("link");
        symlink("missing", &link).unwrap();
        assert!(taken(&link).unwrap());
        // As `write_new` finds it.
        assert!(write_new(&link, b"sealed").is_err());
        assert!(taken(&link).unwrap());
        fs::write(&file, b"sealed").unwrap();
        assert!(taken(&file).unwrap());
        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn a_new_file_is_never_written_over_one() {
        let directory = directory("write-new");
        let file = directory.join("sealed.bin");
        assert!(matches!(
            write_new(&file, b"first").unwrap(),
            Published::Synced
        ));
        let error = write_new(&file, b"second").unwrap_err();
        assert!(
            error.to_string().contains("names a different file"),
            "{error:#}"
        );
        let retained = &error.downcast_ref::<Unconfirmed>().unwrap().temporary;
        assert_eq!(fs::read(retained).unwrap(), b"second");
        assert_eq!(fs::read(&file).unwrap(), b"first");
        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn a_file_whose_directory_was_not_synced_is_written_all_the_same() {
        let directory = directory("unsynced");
        let file = directory.join("sealed.bin");
        // Before the file has its name, a failure is an error, and leaves nothing.
        assert!(write_new(&directory.join("missing").join("sealed.bin"), b"sealed").is_err());
        assert!(!taken(&file).unwrap());
        // Once it has its name, the file is there, whatever its directory's sync says.
        let unsynced = |_: &Path| -> Result<()> { bail!("the disk fails") };
        let published = publish_new(
            &file,
            b"sealed",
            |src, dst| fs::hard_link(src, dst),
            unsynced,
        )
        .unwrap();
        let Published::Unsynced(error) = published else {
            panic!("{published:?}");
        };
        assert!(error.to_string().contains("the disk fails"), "{error:#}");
        assert_eq!(fs::read(&file).unwrap(), b"sealed");
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn a_link_that_is_made_and_answered_as_failed_is_a_file_that_was_written() {
        let directory = directory("answered");
        for (i, kind) in [io::ErrorKind::AlreadyExists, io::ErrorKind::Other]
            .into_iter()
            .enumerate()
        {
            let file = directory.join(format!("sealed-{i}.bin"));
            let link = |new: &Path, name: &Path| {
                fs::hard_link(new, name)?;
                Err(kind.into())
            };
            let published = publish_new(&file, b"sealed", link, sync_directory).unwrap();
            assert!(matches!(published, Published::Synced));
            assert_eq!(fs::read(file).unwrap(), b"sealed");
        }
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 2);
        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn a_failed_link_keeps_the_key_even_when_its_destination_looks_absent() {
        let directory = directory("unconfirmed");
        for sync_fails in [false, true] {
            let file = directory.join(format!("sealed-{sync_fails}.bin"));
            let link = |_: &Path, _: &Path| Err(io::Error::other("link timed out"));
            let sync = |temporary: &Path| {
                assert_ne!(temporary, file.as_path());
                assert_eq!(fs::read(temporary).unwrap(), b"sealed");
                if sync_fails {
                    bail!("directory sync failed");
                }
                sync_directory(temporary)
            };
            let error = publish_new(&file, b"sealed", link, sync).unwrap_err();
            let retained = &error.downcast_ref::<Unconfirmed>().unwrap().temporary;
            assert_eq!(fs::read(retained).unwrap(), b"sealed");
            let said = format!("{error:#}");
            assert!(said.contains("could not confirm publication at"), "{said}");
            assert!(said.contains(retained.to_str().unwrap()));
            assert_eq!(said.contains("durable storage"), sync_fails);

            // A later boot with the same PID can publish its own key beside the retained one.
            assert!(matches!(
                write_new(&file, b"another key").unwrap(),
                Published::Synced
            ));
            assert_eq!(
                fs::hard_link(retained, &file).unwrap_err().kind(),
                io::ErrorKind::AlreadyExists
            );
            assert_eq!(fs::read(&file).unwrap(), b"another key");
            assert_eq!(fs::read(retained).unwrap(), b"sealed");
        }
        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn a_replaced_file_leaves_the_file_it_linked_to() {
        let directory = directory("write-replacing");
        let sealed = directory.join("sealed.bin");
        fs::write(&sealed, b"sealed").unwrap();
        let hard = directory.join("hard");
        fs::hard_link(&sealed, &hard).unwrap();
        let symbolic = directory.join("symbolic");
        symlink(&sealed, &symbolic).unwrap();
        for document in [hard, symbolic] {
            let published = write_replacing(&document, b"document").unwrap();
            assert!(matches!(published, Published::Synced), "{published:?}");
            assert_eq!(fs::read(&document).unwrap(), b"document");
            assert_eq!(fs::read(&sealed).unwrap(), b"sealed");
        }
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 3);
        fs::remove_dir_all(&directory).unwrap();
    }
}
