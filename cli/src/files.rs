//! Files that the command line must not lose: a sealed key, which alone restores an enclave's key,
//! and a generation document, which an enclave returns once. Each is written whole to a new file
//! in its directory, then published under its name, so that a failure leaves no partial file there.
use anyhow::{Context as _, Result, bail, ensure};
use std::{
    fs,
    io::{self, Write as _},
    os::unix::fs::{MetadataExt as _, OpenOptionsExt as _},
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

/// Whether the name is taken, including by a dangling symlink.
fn taken(file: &Path) -> Result<bool> {
    match fs::symlink_metadata(file) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error).with_context(|| format!("look up {}", file.display())),
    }
}

/// Exclusive first boot for one sealed file. The lock also holds its KMS recovery record.
#[derive(Debug)]
pub(crate) struct SealedKeyCreation {
    file: PathBuf,
    lock: fs::File,
}

impl SealedKeyCreation {
    pub(crate) fn path(&self) -> &Path {
        &self.file
    }

    pub(crate) fn lock_path(file: &Path) -> PathBuf {
        file.with_added_extension("lock")
    }

    pub(crate) fn pending_path(file: &Path) -> PathBuf {
        file.with_added_extension("pending")
    }

    pub(crate) fn acquire(file: &Path) -> Result<Self> {
        ensure!(
            file.file_name().is_some(),
            "{} names no file",
            file.display()
        );
        let path = Self::lock_path(file);
        let (lock, metadata) = acquire_sealing_lock(&path)?;
        ensure!(
            !taken(file)?,
            "{} already exists. Omit --create-sealed-key to restore its key",
            file.display()
        );
        let pending = Self::pending_path(file);
        ensure!(
            metadata.len() == 0 && !taken(&pending)?,
            "unfinished sealed key creation for {}: check the KMS record in {} and any \
             sealed key in {} before retrying",
            file.display(),
            path.display(),
            pending.display()
        );
        // The lock name must survive a crash along with the record written before CreateKey.
        sync_directory(&path)?;
        Ok(Self {
            file: file.to_owned(),
            lock,
        })
    }

    pub(crate) fn record(&self, line: &str) -> io::Result<()> {
        (&self.lock).write_all(format!("{line}\n").as_bytes())?;
        self.lock.sync_all()
    }

    pub(crate) fn publish(&self, bytes: &[u8]) -> Result<Published> {
        let pending = Self::pending_path(&self.file);
        let mut new = fs::File::options()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&pending)
            .with_context(|| format!("create {}", pending.display()))?;
        new.write_all(bytes)
            .and_then(|()| new.sync_all())
            .with_context(|| format!("write {}: it may be incomplete", pending.display()))?;
        sync_directory(&pending)?;
        fs::hard_link(&pending, &self.file).with_context(|| {
            format!(
                "link the complete sealed key at {} to {}",
                pending.display(),
                self.file.display()
            )
        })?;
        if let Err(error) = sync_directory(&self.file) {
            return Ok(Published::Unsynced(error));
        }
        // Both names are durable. Retire the recovery record after removing the staging name.
        let cleanup = || -> Result<()> {
            fs::remove_file(&pending)?;
            sync_directory(&pending)?;
            self.lock.set_len(0)?;
            self.lock.sync_all()?;
            Ok(())
        };
        if let Err(error) = cleanup() {
            let _ = writeln!(
                io::stderr(),
                "the sealed key is saved at {}; could not finish clearing {} and {}: {error:#}",
                self.file.display(),
                pending.display(),
                Self::lock_path(&self.file).display()
            );
        }
        Ok(Published::Synced)
    }
}

/// The recovery record is appended to and later truncated, so only this path may name it.
fn acquire_sealing_lock(path: &Path) -> Result<(fs::File, fs::Metadata)> {
    let mut options = fs::File::options();
    options.read(true).append(true).mode(0o600);
    let lock = match options.create_new(true).open(path) {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            let entry = fs::symlink_metadata(path)?;
            ensure!(
                entry.is_file() && entry.nlink() == 1,
                "{} must be a regular file without other links",
                path.display()
            );
            options.create_new(false).open(path)
        }
        result => result,
    }
    .with_context(|| format!("open sealing lock {}", path.display()))?;
    lock.try_lock()
        .with_context(|| format!("cannot acquire sealing lock {}", path.display()))?;
    let held = lock.metadata()?;
    let named = fs::symlink_metadata(path)?;
    ensure!(
        held.is_file()
            && held.nlink() == 1
            && (held.dev(), held.ino()) == (named.dev(), named.ino()),
        "{} no longer names the sealing lock",
        path.display()
    );
    Ok((lock, held))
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
    fn same_file_resolves_hard_links_and_symlinks() {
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
    fn dangling_symlink_reserves_its_path() {
        let directory = directory("taken");
        let file = directory.join("sealed.bin");
        assert!(!taken(&file).unwrap());
        let link = directory.join("link");
        symlink("missing", &link).unwrap();
        assert!(taken(&link).unwrap());
        assert!(SealedKeyCreation::acquire(&link).is_err());
        assert!(taken(&link).unwrap());
        fs::write(&file, b"sealed").unwrap();
        assert!(taken(&file).unwrap());
        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn only_one_creator_publishes_a_sealed_key() {
        let dir = directory("one-creator");
        let file = dir.join("sealed");
        let creator = SealedKeyCreation::acquire(&file).unwrap();
        assert!(SealedKeyCreation::acquire(&file).is_err());
        creator.record("create key").unwrap();
        assert!(matches!(
            creator.publish(b"sealed key").unwrap(),
            Published::Synced
        ));
        drop(creator);
        assert_eq!(fs::read(&file).unwrap(), b"sealed key");
        assert_eq!(fs::read(SealedKeyCreation::lock_path(&file)).unwrap(), b"");
        assert!(!taken(&SealedKeyCreation::pending_path(&file)).unwrap());
        assert!(SealedKeyCreation::acquire(&file).is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn publication_collision_keeps_the_key_and_record() {
        let dir = directory("collision");
        let file = dir.join("sealed");
        let creator = SealedKeyCreation::acquire(&file).unwrap();
        creator.record("create key").unwrap();
        fs::write(&file, b"existing").unwrap();
        assert!(creator.publish(b"new key").is_err());
        assert_eq!(fs::read(&file).unwrap(), b"existing");
        let pending = SealedKeyCreation::pending_path(&file);
        assert_eq!(fs::read(&pending).unwrap(), b"new key");
        assert_eq!(
            fs::read(SealedKeyCreation::lock_path(&file)).unwrap(),
            b"create key\n"
        );
        drop(creator);
        fs::remove_file(&file).unwrap();
        fs::write(SealedKeyCreation::lock_path(&file), []).unwrap();
        assert!(
            SealedKeyCreation::acquire(&file).is_err(),
            "a retained staging file blocks a new boot"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn process_exit_releases_the_lock_and_preserves_the_creation_record() {
        const CHILD_PATH: &str = "ZKVM_TEE_TEST_CRASH_BEFORE_SEALED_FILE";
        if let Some(file) = std::env::var_os(CHILD_PATH) {
            let creator = SealedKeyCreation::acquire(Path::new(&file)).unwrap();
            creator.record("boot time and signer").unwrap();
            std::process::exit(23); // Skip every destructor.
        }
        let dir = directory("interrupted");
        let file = dir.join("sealed");
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "files::tests::process_exit_releases_the_lock_and_preserves_the_creation_record",
            ])
            .env(CHILD_PATH, &file)
            .output()
            .unwrap();
        assert_eq!(child.status.code(), Some(23), "{child:?}");
        let error = SealedKeyCreation::acquire(&file).unwrap_err();
        assert!(
            error.to_string().contains("unfinished sealed key creation"),
            "{error:#}"
        );
        assert_eq!(
            fs::read(SealedKeyCreation::lock_path(&file)).unwrap(),
            b"boot time and signer\n"
        );
        assert!(!taken(&file).unwrap());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn sealing_lock_rejects_symlinks_and_hard_links() {
        let dir = directory("lock-links");
        let file = dir.join("sealed");
        let path = SealedKeyCreation::lock_path(&file);
        let target = dir.join("other");
        symlink(&target, &path).unwrap();
        assert!(SealedKeyCreation::acquire(&file).is_err());
        assert!(!taken(&target).unwrap());
        fs::write(&target, []).unwrap();
        assert!(SealedKeyCreation::acquire(&file).is_err());
        fs::remove_file(&path).unwrap();
        fs::hard_link(&target, &path).unwrap();
        assert!(SealedKeyCreation::acquire(&file).is_err());
        assert_eq!(fs::read(&target).unwrap(), b"");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn replacing_a_link_preserves_its_target() {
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
