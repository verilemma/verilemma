"""Install a project-local Kani toolchain from pinned release archives."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile

VERSION = "0.68.0"
NIGHTLY = "2026-08-21"
LINUX = "x86_64-unknown-linux-gnu"
MAC = "aarch64-apple-darwin"
LOCK = json.loads(Path(__file__).with_name("toolchains.json").read_text())


def digest(path):
    sha = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            sha.update(block)
    return sha.hexdigest()


def install(target, root, cache):
    root = root.resolve()
    root.mkdir(parents=True, exist_ok=False)
    with tempfile.TemporaryDirectory() as tmp:
        for component, expected in LOCK[target]["archives"].items():
            if component == "kani":
                name = f"kani-{VERSION}-{target}.tar.gz"
                url = f"https://github.com/model-checking/kani/releases/download/kani-{VERSION}/{name}"
            else:
                name = f"{component}-nightly-{target}.tar.xz"
                url = f"https://static.rust-lang.org/dist/{NIGHTLY}/{name}"
            archive = (cache or Path(tmp)) / name
            if not cache:
                subprocess.run(["curl", "-fsSL", "--retry", "3", url, "-o", archive], check=True)
            if digest(archive) != expected:
                raise ValueError(f"digest mismatch for {name}")
            dest = root if component == "kani" else Path(tmp)
            subprocess.run(["tar", "xf", archive, "-C", dest], check=True)
            if component != "kani":
                installer = dest / f"{component}-nightly-{target}" / "install.sh"
                subprocess.run([installer, f"--prefix={root}/toolchain", "--disable-ldconfig"], check=True)
    bundle = root / f"kani-{VERSION}"
    if (bundle / "rust-toolchain-version").read_text().strip() != f"nightly-{NIGHTLY}-{target}":
        raise ValueError("release and Rust toolchain mismatch")
    (bundle / "toolchain").symlink_to("../toolchain", target_is_directory=True)
    for tool, expected in LOCK[target]["binaries"].items():
        directory = root / "toolchain" if tool == "rustc" else bundle
        if digest(directory / "bin" / tool) != expected:
            raise ValueError(f"installed tool mismatch: {tool}")
    plugin = bundle / "bin" / "cargo-kani"
    plugin.write_text('#!/bin/sh\nexec "$(dirname "$0")/kani-driver" "$@"\n')
    plugin.chmod(0o755)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target", choices=LOCK)
    parser.add_argument("root", type=Path)
    parser.add_argument("--cache", type=Path, help="Read release archives from an offline directory")
    args = parser.parse_args()
    install(args.target, args.root, args.cache)
