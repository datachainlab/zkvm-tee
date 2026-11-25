//! Reproducible Docker build of the zkvm-tee test Guests into `target/risc0-test-guests`.
//!
//! Each Guest is built by `risc0-build` in a pinned Docker image. The record `NAME.json` pins the
//! ELF (`ProgramBinary`) by SHA-256, its image ID and every source file, including the shared
//! Guest manifest and lockfile, this builder, the support package that it shares with SP1's, and
//! the toolchain file. A source change during the build fails it.
//!
//! Arguments name the Guests to build, each by its package or its directory; without any, every
//! Guest is built.
use anyhow::{Context, Result, ensure};
use cargo_metadata::MetadataCommand;
use risc0_build::{DockerOptionsBuilder, GuestOptionsBuilder, build_package};
use serde_json::json;
use std::{
    env, fs,
    path::{Path, PathBuf},
};
use zkvm_tee_test_support::{
    guest_names::chosen,
    guest_pins::{pin, pins},
};

/// Guest builder image (`risc0-build` tag and digest).
const DOCKER_IMAGE: &str =
    "r0.1.91.1@sha256:fafb377a44e1cfca415577c48d2f7012bda99ed36f2fae27f9a663b9fe6048f0";

/// Package names, which are also the record names, under `risc0/test-guests/`.
const GUESTS: [(&str, &str); 5] = [
    ("zkvm-tee-risc0-test-leaf", "leaf"),
    ("zkvm-tee-risc0-test-compose", "compose"),
    ("zkvm-tee-risc0-test-bypass", "bypass"),
    ("zkvm-tee-risc0-test-probe", "probe"),
    ("zkvm-tee-risc0-test-edge", "edge"),
];

fn build(package: &str, directory: &str, root: &Path, output: &Path) -> Result<()> {
    let guest_workspace = root.join("risc0/test-guests");
    let guest_root = guest_workspace.join(directory);
    let metadata = MetadataCommand::new()
        .manifest_path(guest_root.join("Cargo.toml"))
        .other_options(vec!["--locked".into(), "--offline".into()])
        .exec()?;
    let guest = metadata.root_package().context("Guest package")?;
    ensure!(guest.name.as_str() == package, "unexpected Guest package");
    let roots = [
        guest_root,
        guest_workspace,
        root.join("risc0/test-guests/builder"),
        root.join("crates/test-support"),
    ];
    let others = [root.join("rust-toolchain.toml")];
    let before = pins(&roots, &others)?;

    let docker = DockerOptionsBuilder::default()
        .root_dir(root)
        .docker_container_tag(DOCKER_IMAGE)
        .env(vec![(
            "CARGO_NET_GIT_FETCH_WITH_CLI".into(),
            "false".into(),
        )])
        .build()?;
    let options = GuestOptionsBuilder::default().use_docker(docker).build()?;
    let built = build_package(guest, output.join("build").join(package), options)?;
    ensure!(
        built.len() == 1 && built[0].name == package,
        "one exact Guest binary required"
    );
    let image = risc0_binfmt::compute_image_id(&built[0].elf)?;
    ensure!(image == built[0].image_id, "Guest image ID drift");

    let after = pins(&roots, &others)?;
    ensure!(before == after, "Guest inputs changed during build");
    let elf = output.join(format!("{package}.elf"));
    fs::write(&elf, built[0].elf.as_ref())?;
    let record = json!({"schema": 1, "name": package, "imageId": image.to_string(), "elf": pin(&elf)?,
        "sourceRoots": roots, "sourceFiles": after, "dockerImage": DOCKER_IMAGE});
    fs::write(
        output.join(format!("{package}.json")),
        serde_json::to_vec_pretty(&record)?,
    )?;
    println!("built {package} image {image}");
    Ok(())
}

fn main() -> Result<()> {
    ensure!(
        env::var_os("RISC0_DOCKER_CONTAINER_TAG").is_none_or(|value| value == DOCKER_IMAGE),
        "RISC0_DOCKER_CONTAINER_TAG must be unset or match the pinned Docker image"
    );
    ensure!(
        env::var_os("RISC0_SKIP_BUILD").is_none_or(|value| value.is_empty()),
        "RISC0_SKIP_BUILD is not permitted"
    );
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()?;
    let output = root.join("target/risc0-test-guests");
    let names: Vec<String> = env::args().skip(1).collect();
    let guests = chosen(&GUESTS, &names)?;
    fs::create_dir_all(&output)?;
    for (package, directory) in guests {
        build(package, directory, &root, &output)?;
    }
    Ok(())
}
