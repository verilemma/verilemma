"""Rehearse alpha publication in a disposable copy. Never upload packages."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile

ROOT = Path(__file__).resolve().parents[2]
VERSION = "0.1.0-alpha.1"
PRIVATE = {"minimal-arithmetic", "verilemma-assist"}


def stage(work):
    for name in ["Cargo.toml", "Cargo.lock", "LICENSE", "rust-toolchain.toml"]:
        shutil.copyfile(ROOT / name, work / name)
    for name in ["crates", "docs/alpha", "examples/minimal-arithmetic"]:
        shutil.copytree(ROOT / name, work / name, ignore=shutil.ignore_patterns("target"))
    manifest = work / "Cargo.toml"
    text = manifest.read_text()
    if text.count("publish = false") != 1:
        raise ValueError("expected disabled workspace publication")
    manifest.write_text(text.replace("publish = false", 'publish = ["crates-io"]'))


def unpack(archive, dest, name):
    prefix = f"{name}-{VERSION}/"
    expected = {"LICENSE": ROOT / "LICENSE", "README.md": ROOT / "docs/alpha/README.md"}
    if name == "cargo-verilemma":
        expected["templates/verilemma.toml"] = ROOT / "crates" / name / "templates/verilemma.toml"
    with tarfile.open(archive) as tar:
        seen = set()
        for entry in tar:
            path = entry.name.removeprefix(prefix)
            if (not entry.isfile() or not entry.name.startswith(prefix)
                    or path in seen or ".." in Path(path).parts or Path(path).is_absolute()
                    or not (path.startswith("src/") or path in expected
                            or path in {"Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json"})):
                raise ValueError(f"unexpected archive entry: {entry.name}")
            seen.add(path)
            data = tar.extractfile(entry).read()
            if path in expected and data != expected[path].read_bytes():
                raise ValueError(f"changed {path}")
            target = dest / name / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
        if not set(expected) <= seen:
            raise ValueError(f"missing package files: {name}")


def rehearse(work, offline):
    stage(work)
    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = str(work / "target")
    meta = json.loads(subprocess.check_output([
        "cargo", "metadata", "--no-deps", "--locked", "--format-version", "1"
    ], cwd=work, env=env))
    candidates = {p["name"] for p in meta["packages"] if p["publish"] == ["crates-io"]}
    if candidates != {"verilemma", "cargo-verilemma"}:
        raise ValueError("unexpected candidate set")
    selection = ["--workspace", "--locked", "--exclude", "minimal-arithmetic",
                 "--exclude", "verilemma-assist"]
    if not offline:
        subprocess.run(["cargo", "publish", "--dry-run", "--registry", "crates-io", *selection],
                       cwd=work, env=env, check=True)
    # Publish dry runs do not promise to retain archives. Always create our own
    # offline package set for the separate content audit and rebuild below.
    subprocess.run(["cargo", "package", "--offline", "--no-verify", *selection],
                   cwd=work, env=env, check=True)
    packages = work / "target/package"
    dest = work / "unpacked"
    for name in sorted(candidates):
        unpack(packages / f"{name}-{VERSION}.crate", dest, name)
    # Resolve internal packages only from freshly unpacked archives.
    patches = "".join(f'{name} = {{ path = "{name}" }}\n' for name in sorted(candidates))
    (dest / "Cargo.toml").write_text(
        '[workspace]\nresolver = "3"\nmembers = ["*"]\n[patch.crates-io]\n' + patches)
    shutil.copyfile(work / "Cargo.lock", dest / "Cargo.lock")
    subprocess.run(["cargo", "build", "--offline", "--locked", "--workspace"],
                   cwd=dest, env=env, check=True)
    cli = work / "target/debug/cargo-verilemma"
    project = work / "examples/minimal-arithmetic"
    result = subprocess.check_output([cli, "verilemma", "plan", "--profile", "ci",
                                      "--manifest-path", project / "verilemma.toml",
                                      "--contracts", project / "contracts.lock"], text=True, cwd=dest)
    if not all(key in result for key in ("ADD-01", "ADD-02", "plan only")):
        raise ValueError("unexpected packaged CLI output")
    print("Verified two alpha archives and both planned properties. No uploads.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--offline", action="store_true", help="package and rebuild without a registry check")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        rehearse(Path(tmp).resolve(), args.offline)
