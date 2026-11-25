#!/usr/bin/env python3
"""Fetch RISC Zero's recursion programs into Cargo's checkout of the fork.

The programs are Git LFS files of `risc0-circuit-recursion-zkrs` and
`risc0-circuit-recursion-control-zkrs`, which RISC Zero's prover needs. Cargo checks out a Git
dependency without Git LFS, so the crates' build scripts would find only the pointers. This
fetches the files that the locked revision's pointers name from the fork's LFS store and checks
each file's SHA-256 and size against its pointer. Arguments go to `cargo metadata`, such as
`--offline`.
"""

import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from urllib.parse import urlsplit

MANIFEST = Path(__file__).resolve().parent / "Cargo.toml"
ASSETS = (
    "risc0/circuit/recursion-control-zkrs/src/zkrs.tar.xz",
    "risc0/circuit/recursion-zkrs/src/zkrs.tar.xz",
)
POINTER = re.compile(
    r"version https://git-lfs.github.com/spec/v1\noid sha256:([0-9a-f]{64})\nsize (\d+)\n"
)


def run(*args, cwd=None, capture=False):
    # Git LFS downloads nothing on its own: only the fetch below does.
    env = dict(os.environ, GIT_LFS_SKIP_SMUDGE="1")
    result = subprocess.run(
        args, cwd=cwd, env=env, check=True, text=True,
        stdout=subprocess.PIPE if capture else None,
    )
    return result.stdout


def matches(path, oid, size):
    if not path.is_file() or path.stat().st_size != size:
        return False
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest() == oid


def main():
    try:
        run("git", "lfs", "version", capture=True)
    except (OSError, subprocess.CalledProcessError):
        sys.exit("Git LFS is required: install git-lfs")
    metadata = json.loads(run(
        os.environ.get("CARGO", "cargo"), "metadata", "--locked", "--format-version=1",
        "--manifest-path", str(MANIFEST), *sys.argv[1:], capture=True,
    ))
    package = next(
        (p for p in metadata["packages"] if p["name"] == "risc0-circuit-recursion-zkrs"), None
    )
    if package is None:
        sys.exit(f"risc0-circuit-recursion-zkrs is not in {MANIFEST}'s dependencies")
    source = package["source"] or ""
    if not source.startswith("git+"):
        sys.exit(f"risc0-circuit-recursion-zkrs is not a Git dependency: {source!r}")
    url = urlsplit(source.removeprefix("git+"))
    remote = url._replace(query="", fragment="").geturl()
    revision = url.fragment
    checkout = Path(run(
        "git", "rev-parse", "--show-toplevel",
        cwd=Path(package["manifest_path"]).parent, capture=True,
    ).strip())
    head = run("git", "rev-parse", "HEAD", cwd=checkout, capture=True).strip()
    if head != revision:
        sys.exit(f"{checkout} is at {head}, not at the locked {revision}")

    pointers = []
    for asset in ASSETS:
        match = POINTER.fullmatch(
            run("git", "show", f"{revision}:{asset}", cwd=checkout, capture=True)
        )
        if not match:
            sys.exit(f"{asset} is not a Git LFS pointer at {revision}")
        pointers.append((checkout / asset, match[1], int(match[2])))

    fetched = not all(matches(*pointer) for pointer in pointers)
    if fetched:
        # The checkout's own remote is Cargo's local database, which has no LFS store.
        run(
            "git", "-c", f"remote.fork.url={remote}", "lfs", "fetch",
            f"--include={','.join(ASSETS)}", "--exclude=", "fork", revision, cwd=checkout,
        )
        run("git", "lfs", "checkout", *ASSETS, cwd=checkout)
    for path, oid, size in pointers:
        # Files that were there matched above: only fetched ones are checked again.
        if fetched and not matches(path, oid, size):
            sys.exit(f"{path} does not match its pointer: sha256 {oid}, {size} bytes")
        print(f"{path}: sha256 {oid}, {size} bytes")


if __name__ == "__main__":
    main()
