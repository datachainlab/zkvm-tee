//! Files that the command line must not lose: a sealed key, which alone restores an enclave's key,
//! and a generation document, which an enclave returns once. Each is written whole to a new file
//! beside its own, then published under its name, so that a failure leaves no partial file there.
use anyhow::{Context as _, Result, bail};
use std::{
    ffi::OsString,
    fs,
    io::{self, Write as _},
    os::unix::fs::MetadataExt as _,
    path::{Path, PathBuf},
};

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

/// Write `bytes` to `file`, which must not exist, and never over one: another `init` may have
/// sealed a key into it since this one found it missing.
pub(crate) fn write_new(file: &Path, bytes: &[u8]) -> Result<()> {
    let temporary = written(file, bytes)?;
    let published = fs::hard_link(&temporary, file);
    let _ = fs::remove_file(&temporary);
    match published {
        Ok(()) => sync_directory(file),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => bail!(
            "{} appeared while the enclave sealed its key, sealed by another init: this \
             enclave's key is not saved, so terminate the enclave",
            file.display()
        ),
        Err(error) => Err(error).with_context(|| format!("create {}", file.display())),
    }
}

/// Write `bytes` to `file`, in place of what it names: a link there is replaced, not followed, so
/// that no other file changes.
pub(crate) fn write_replacing(file: &Path, bytes: &[u8]) -> Result<()> {
    let temporary = written(file, bytes)?;
    if let Err(error) = fs::rename(&temporary, file) {
        let _ = fs::remove_file(&temporary);
        return Err(error).with_context(|| format!("write {}", file.display()));
    }
    sync_directory(file)
}

/// A new file beside `file`, with `bytes` on disk.
fn written(file: &Path, bytes: &[u8]) -> Result<PathBuf> {
    let name = file
        .file_name()
        .with_context(|| format!("{} names no file", file.display()))?;
    let mut temporary = OsString::from(".");
    temporary.push(name);
    temporary.push(format!(".{}.tmp", std::process::id()));
    let temporary = file.with_file_name(temporary);
    let mut new = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .with_context(|| format!("create {}", temporary.display()))?;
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
        fs::write(&file, b"sealed").unwrap();
        assert!(taken(&file).unwrap());
        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn a_new_file_is_never_written_over_one() {
        let directory = directory("write-new");
        let file = directory.join("sealed.bin");
        write_new(&file, b"first").unwrap();
        let error = write_new(&file, b"second").unwrap_err();
        assert!(error.to_string().contains("another init"), "{error:#}");
        assert_eq!(fs::read(&file).unwrap(), b"first");
        // Nothing is left beside it.
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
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
            write_replacing(&document, b"document").unwrap();
            assert_eq!(fs::read(&document).unwrap(), b"document");
            assert_eq!(fs::read(&sealed).unwrap(), b"sealed");
        }
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 3);
        fs::remove_dir_all(&directory).unwrap();
    }
}
