//! Reproducible Docker build of SP1's test Guests into `target/sp1-test-guests`.
//!
//! Each Guest is built by `sp1-build` in SP1's Docker image, pinned by digest. The record
//! `NAME.json` pins the ELF by SHA-256 and every source file: the Guest, the shared Guest manifest
//! and lockfile, this builder, and the support package that it shares with RISC Zero's. A source
//! change during the build fails it.
//!
//! Arguments name the Guests to build, each by its package or its directory; without any, every
//! Guest is built.
use anyhow::{Context, Result, ensure};
use serde_json::json;
use sp1_build::{BuildArgs, execute_build_program};
use std::{
    env, fs,
    path::{Path, PathBuf},
};
use zkvm_tee_test_support::{
    guest_names::chosen,
    guest_pins::{pin, pins},
};

/// `ghcr.io/succinctlabs/sp1` tag and digest of SP1 6.10.0's Guest builder image.
const DOCKER_TAG: &str =
    "v6.10.0@sha256:9363a70004271de441e863612c7aefbbc5c36f371f111cd8abb1672fa5ea99f1";

/// Package names, which are also the record names, under `sp1/test-guests/`.
const GUESTS: [(&str, &str); 4] = [
    ("zkvm-tee-sp1-test-leaf", "leaf"),
    ("zkvm-tee-sp1-test-bypass", "bypass"),
    ("zkvm-tee-sp1-test-compose", "compose"),
    ("zkvm-tee-sp1-test-probe", "probe"),
];

fn build(package: &str, directory: &str, root: &Path, output: &Path) -> Result<()> {
    let guest_workspace = root.join("sp1/test-guests");
    let guest_root = guest_workspace.join(directory);
    let roots = [
        guest_root.clone(),
        guest_workspace.clone(),
        root.join("sp1/test-guests/builder"),
        root.join("crates/test-support"),
    ];
    let before = pins(&roots, &[])?;
    let args = BuildArgs {
        docker: true,
        tag: DOCKER_TAG.into(),
        locked: true,
        packages: vec![package.into()],
        workspace_directory: Some(guest_workspace.to_string_lossy().into_owned()),
        ..BuildArgs::default()
    };
    let built = execute_build_program(&args, Some(guest_root))?;
    ensure!(
        built.len() == 1 && built[0].0 == package,
        "one exact Guest binary required"
    );
    let after = pins(&roots, &[])?;
    ensure!(before == after, "Guest inputs changed during build");
    let elf = output.join(format!("{package}.elf"));
    fs::copy(&built[0].1, &elf).with_context(|| format!("copy {}", built[0].1))?;
    let record = json!({"schema": 1, "name": package, "elf": pin(&elf)?, "sourceRoots": roots,
        "sourceFiles": after, "dockerImage": format!("ghcr.io/succinctlabs/sp1:{DOCKER_TAG}")});
    fs::write(
        output.join(format!("{package}.json")),
        serde_json::to_vec_pretty(&record)?,
    )?;
    println!("built {package}");
    Ok(())
}

fn main() -> Result<()> {
    ensure!(
        env::var_os("SP1_DOCKER_IMAGE").is_none(),
        "SP1_DOCKER_IMAGE must be unset: the builder pins SP1's image"
    );
    ensure!(
        env::var_os("SP1_SKIP_PROGRAM_BUILD").is_none(),
        "SP1_SKIP_PROGRAM_BUILD is not permitted"
    );
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()?;
    let output = root.join("target/sp1-test-guests");
    let names: Vec<String> = env::args().skip(1).collect();
    let guests = chosen(&GUESTS, &names)?;
    fs::create_dir_all(&output)?;
    for (package, directory) in guests {
        build(package, directory, &root, &output)?;
    }
    Ok(())
}
