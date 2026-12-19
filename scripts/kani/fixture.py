"""Reviewed input set for the dependency-free arithmetic experiment."""
from hashlib import sha256
from pathlib import Path

from worker import ROOT

# Re-review both manifests and the only permitted cfg(kani) module together.
MANIFESTS = {
    "Cargo.toml": "313a5f2cf5f76b599455f9cd70c38b0fe783b8c31778f159360f107258d55866",
    "examples/minimal-arithmetic/Cargo.toml": "c42f8b5900577c919535042010f29e86e68c2c08cb345787392e23b03faafbfa",
}
SOURCES = {
    "lib.rs": "41cd9254d04976d89247cddc226f8e3d0489804b7bcff4f2a2bd8642cbf130b5",
    "verification.rs": "572f11e6e2dc448c7eb2cd6a3097a9fbac0a08aa30bd0c5471bab1a2ddf54374",
}
MANIFEST = """[workspace]
[package]
name = "minimal-arithmetic"
version = "0.1.0-alpha.1"
edition = "2024"
publish = false

[lints.rust]
unsafe_code = "forbid"
unexpected_cfgs = { level = "warn", check-cfg = ['cfg(kani)'] }
"""


def check_configuration(root=ROOT):
    package = root / "examples/minimal-arithmetic"
    for path in (root, root / "examples", package):
        for name in (".cargo/config", ".cargo/config.toml"):
            if (path / name).exists():
                raise ValueError(f"unreviewed Cargo configuration: {path / name}")
    if (package / "build.rs").exists():
        raise ValueError("unreviewed build script")
    for name, expected in MANIFESTS.items():
        path = root / name
        if path.resolve() != path or sha256(path.read_bytes()).hexdigest() != expected:
            raise ValueError(f"unreviewed manifest: {name}")


# Check the actual bytes written in the worker before any control is appended.
STAGING = f"expected = {SOURCES!r}\nmanifest = {MANIFEST!r}\n" + r'''
from hashlib import sha256
from pathlib import Path
import sys

root = Path.cwd()
src = root / "src"
src.mkdir()
for name, digest in expected.items():
    path = Path("/input") / name
    if path.resolve() != path or not path.is_file():
        raise SystemExit(f"invalid fixture: {name}")
    data = path.read_bytes()
    if sha256(data).hexdigest() != digest:
        raise SystemExit(f"unreviewed fixture: {name}")
    (src / name).write_bytes(data)
(root / "Cargo.toml").write_text(manifest)
'''
