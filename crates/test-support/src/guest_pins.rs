//! The inputs of a test Guest's build, for both zkVMs' Guest builders: which files they are, and
//! their SHA-256, as a build record lists them.
use anyhow::Result;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs, io,
    path::{Path, PathBuf},
};

/// What a build reads under each of its source roots.
const PACKAGE_INPUTS: [&str; 4] = ["Cargo.toml", "Cargo.lock", "build.rs", "src"];

fn files(path: &Path, out: &mut BTreeSet<PathBuf>) -> io::Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.is_dir() {
        for entry in fs::read_dir(path)? {
            files(&entry?.path(), out)?;
        }
    } else if metadata.is_file() {
        out.insert(path.to_path_buf());
    } else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("regular source file required: {}", path.display()),
        ));
    }
    Ok(())
}

/// The regular files of the roots' inputs and the files `others`, each once, in the order of
/// their paths.
fn source_files(roots: &[PathBuf], others: &[PathBuf]) -> io::Result<Vec<PathBuf>> {
    let mut paths = BTreeSet::new();
    for root in roots {
        for name in PACKAGE_INPUTS {
            let path = root.join(name);
            // A dangling symlink must be rejected instead of appearing absent.
            if path.try_exists()? || path.is_symlink() {
                files(&path, &mut paths)?;
            }
        }
    }
    for other in others {
        files(other, &mut paths)?;
    }
    Ok(paths.into_iter().collect())
}

/// A file's path and SHA-256.
/// # Errors
/// The file cannot be read.
pub fn pin(path: &Path) -> Result<Value> {
    Ok(json!({"path": path, "sha256": format!("{:x}", Sha256::digest(fs::read(path)?))}))
}

/// The pins of the roots' inputs and of the files `others`.
/// # Errors
/// An input is not a regular file, as a symbolic link is not, or cannot be read.
pub fn pins(roots: &[PathBuf], others: &[PathBuf]) -> Result<Vec<Value>> {
    source_files(roots, others)?
        .iter()
        .map(|path| pin(path))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A package of its own under the system's temporary directory, removed when dropped: a
    /// manifest, a source file and a file outside the package's inputs.
    struct Package(PathBuf);

    impl Package {
        fn new(name: &str) -> Self {
            // The test writes to, and later removes, only a directory that it has made:
            // `create_dir` fails on a path that is there, which is another's, and the next
            // name is tried.
            let mut attempt = 0_u32;
            let root = loop {
                let root = std::env::temp_dir().join(format!(
                    "zkvm-tee-guest-pins-{}-{name}-{attempt}",
                    std::process::id()
                ));
                match fs::create_dir(&root) {
                    Ok(()) => break root,
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => attempt += 1,
                    Err(error) => panic!("{}: {error}", root.display()),
                }
            };
            fs::create_dir(root.join("src")).unwrap();
            fs::write(root.join("Cargo.toml"), "manifest").unwrap();
            fs::write(root.join("src/main.rs"), "source").unwrap();
            fs::write(root.join("other"), "other").unwrap();
            Self(root)
        }
    }

    impl Drop for Package {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn inputs_are_pinned_once_in_path_order_and_follow_their_contents() {
        let package = Package::new("pins");
        let root = &package.0;
        let others = [root.join("other"), root.join("src/main.rs")];
        let before = pins(&[root.clone(), root.clone()], &others).unwrap();
        // The manifest, the other file and the source, each once: the root is given twice, and
        // the source among the others too.
        let expected = ["Cargo.toml", "other", "src/main.rs"].map(|name| json!(root.join(name)));
        let paths: Vec<&Value> = before.iter().map(|pin| &pin["path"]).collect();
        assert_eq!(paths, expected.iter().collect::<Vec<_>>());
        assert_eq!(
            before[0]["sha256"],
            format!("{:x}", Sha256::digest(b"manifest"))
        );
        assert_eq!(pins(std::slice::from_ref(root), &others).unwrap(), before);

        // A changed input, a new one, and one that is gone each show in the pins.
        fs::write(root.join("src/main.rs"), "changed").unwrap();
        assert_ne!(pins(std::slice::from_ref(root), &others).unwrap(), before);
        fs::write(root.join("src/main.rs"), "source").unwrap();
        fs::write(root.join("build.rs"), "build").unwrap();
        assert_ne!(pins(std::slice::from_ref(root), &others).unwrap(), before);
        fs::remove_file(root.join("build.rs")).unwrap();
        assert_eq!(pins(std::slice::from_ref(root), &others).unwrap(), before);
        fs::remove_file(root.join("Cargo.toml")).unwrap();
        assert_ne!(pins(std::slice::from_ref(root), &others).unwrap(), before);
        // A file named among the others must be there.
        assert!(pins(std::slice::from_ref(root), &[root.join("absent")]).is_err());
    }

    #[test]
    fn links_are_refused() {
        use std::os::unix::fs::symlink;
        let package = Package::new("links");
        let root = &package.0;
        assert!(pins(std::slice::from_ref(root), &[]).is_ok());
        // A link to a file among the sources.
        symlink(root.join("other"), root.join("src/link.rs")).unwrap();
        assert!(pins(std::slice::from_ref(root), &[]).is_err());
        fs::remove_file(root.join("src/link.rs")).unwrap();
        // A link to nothing in the place of an input.
        symlink(root.join("absent"), root.join("build.rs")).unwrap();
        assert!(pins(std::slice::from_ref(root), &[]).is_err());
        fs::remove_file(root.join("build.rs")).unwrap();
        assert!(pins(std::slice::from_ref(root), &[]).is_ok());
        // A link named among the others.
        symlink(root.join("other"), root.join("linked")).unwrap();
        assert!(pins(std::slice::from_ref(root), &[root.join("linked")]).is_err());
    }
}
