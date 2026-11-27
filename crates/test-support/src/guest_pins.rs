//! What both zkVMs' Guest builders record of a test Guest's ELF: its path and SHA-256.
use anyhow::Result;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

/// A file's path and SHA-256.
/// # Errors
/// The file cannot be read.
pub fn pin(path: &Path) -> Result<Value> {
    Ok(json!({"path": path, "sha256": format!("{:x}", Sha256::digest(fs::read(path)?))}))
}
