//! RISC Zero test programs from their named build records.
use anyhow::{Context, Result, ensure};
use sha2::{Digest as _, Sha256};
use std::{fs, path::Path};
use zkvm_tee_types::Digest;

#[derive(Clone, Debug)]
pub struct Artifact {
    pub image_id: Digest,
    pub program: Vec<u8>,
}

impl Artifact {
    /// Load `name.json` and the program beside it, `name.elf`, checking the record's schema and
    /// name and the program's SHA-256. The record's `elf.path` is where the builder wrote the
    /// program; reading it from `directory` lets a copy of the directory be used elsewhere, and
    /// checks the file that the tests of that directory run.
    /// The recorded image ID selects expected results; the engine derives the executed ID.
    /// # Errors
    /// The record is missing or malformed, or its program changed since the build.
    pub fn load(directory: &Path, name: &str) -> Result<Self> {
        let record = directory.join(format!("{name}.json"));
        let json: serde_json::Value = serde_json::from_slice(
            &fs::read(&record).with_context(|| format!("read {}", record.display()))?,
        )?;
        ensure!(json["schema"] == 1, "{name}: unsupported record schema");
        ensure!(json["name"] == name, "{name}: unexpected record name");
        let raw = json["imageId"].as_str().context("record imageId")?;
        let image_id: [u8; 32] = hex::decode(raw.trim_start_matches("0x"))?
            .try_into()
            .map_err(|_| anyhow::anyhow!("imageId must be 32 bytes"))?;
        let path = directory.join(format!("{name}.elf"));
        let program = fs::read(&path).with_context(|| format!("read {}", path.display()))?;
        ensure!(
            json["elf"]["sha256"].as_str() == Some(hex::encode(Sha256::digest(&program)).as_str()),
            "{name}: ELF changed since its build record"
        );
        Ok(Self {
            image_id: Digest::from(image_id),
            program,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn artifact_loader_verifies_elf_beside_build_record() {
        let directory =
            std::env::temp_dir().join(format!("zkvm-tee-risc0-testkit-{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        let built = b"the program that was built";
        let record = |path: &Path| {
            let value = json!({
                "schema": 1,
                "name": "guest",
                "imageId": "07".repeat(32),
                "elf": {"path": path, "sha256": hex::encode(Sha256::digest(built))},
            });
            fs::write(directory.join("guest.json"), value.to_string()).unwrap();
        };
        // A copy of the directory: the path where the builder wrote the program is gone.
        record(Path::new("/nowhere/guest.elf"));
        fs::write(directory.join("guest.elf"), built).unwrap();
        let artifact = Artifact::load(&directory, "guest").unwrap();
        assert_eq!(artifact.program, built);
        assert_eq!(artifact.image_id, Digest::from([7; 32]));
        // Another program beside the record, while the builder's path still holds its own.
        let elsewhere = directory.join("built.elf");
        fs::write(&elsewhere, built).unwrap();
        record(&elsewhere);
        fs::write(directory.join("guest.elf"), b"another program").unwrap();
        let error = Artifact::load(&directory, "guest").unwrap_err();
        assert!(error.to_string().contains("changed since"), "{error}");
        fs::remove_dir_all(&directory).unwrap();
    }
}
