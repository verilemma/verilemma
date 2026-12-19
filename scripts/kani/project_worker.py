#!/usr/bin/python3 -I
"""Unsandboxed worker v1 for trusted, standalone macOS arm64 packages."""
import hashlib
import json
import os
import re
from pathlib import Path
import subprocess
import sys
import tempfile

TARGET = "aarch64-apple-darwin"
LOCK_SHA256 = "049b2d886783d06c998102a773bd1f85ae0d310b3ca22ae5772077381f4ba260"


def inventory(home):
    raw = Path(__file__).with_name("toolchains.json").read_bytes()
    if hashlib.sha256(raw).hexdigest() != LOCK_SHA256:
        raise ValueError("unexpected toolchain lock")
    pins = json.loads(raw)[TARGET]["binaries"]
    pins.update({
        "cargo": "fcbdab30a8cbc6b0f4627c70b58777449aa2279abadb58e0dc0c055c328b05f2",
        "cargo-kani": "4ea612aa45d3c40db3eb0d6152b3efc529c488c4dc175f718fce35a385b6356c",
        "goto-instrument": "c8695f345b942275cdbc292e559f474f954141a6d335fe2c3471c700f41af09b",
        "goto-cc": "d9c3dc78ebde6dbaf69e1955b472d73853c6e96fe7a9719a5a57c2a64d3657b8",
        "kissat": "21ac32c68f7e8b4037e57b2f5a525a2a111b2316f1ae42b58d780e5be4a9fa0c",
    })
    for name, digest in pins.items():
        directory = "toolchain" if name in ("cargo", "rustc") else "kani-0.68.0"
        binary = home / directory / "bin" / name
        if hashlib.sha256(binary.read_bytes()).hexdigest() != digest:
            raise ValueError(f"unexpected tool digest: {name}")


def invocation(args):
    flags = []
    if len(args) == 7 and args[0] == "--workspace-v2":
        features, args = args[1], args[2:]
        if features == "*":
            flags = ["--all-features"]
        elif features:
            if not all(re.fullmatch(r"[A-Za-z0-9_][A-Za-z0-9_-]*", f) for f in features.split(",")):
                raise ValueError("invalid feature selection")
            flags = ["--features", features]
    snapshot, package, entry, unwind, target = args
    return snapshot, target, ["cargo", "kani", "--package", package, *flags,
                              "--exact", "--harness", entry, "--default-unwind", unwind,
                              "-Z", "unstable-options", "--export-json"]


def main(args):
    snapshot, target, command = invocation(args)
    if target != TARGET or sys.platform != "darwin" or os.uname().machine != "arm64":
        raise ValueError("expected a native macOS arm64 installation")
    root = Path(snapshot)
    home = Path(os.environ["VERILEMMA_KANI_HOME"]).resolve(strict=True)
    if ":" in str(home) or not (root / "Cargo.lock").is_file():
        raise ValueError("invalid installation path or missing Cargo.lock")
    inventory(home)
    with tempfile.TemporaryDirectory() as tmp:
        scratch = Path(tmp)
        env = {
            "HOME": tmp,
            "CARGO_HOME": str(scratch / "cargo"),
            "CARGO_TARGET_DIR": str(scratch / "build"),
            "CARGO_NET_OFFLINE": "true",
            "PATH": f"{home}/toolchain/bin:{home}/kani-0.68.0/bin:/usr/bin:/bin",
            "DYLD_LIBRARY_PATH": str(home / "toolchain/lib"),
        }
        report = scratch / "result.json"
        result = subprocess.run(
            [*command, str(report)],
            cwd=root, env=env, stdout=sys.stderr)
        if report.is_file():
            sys.stdout.buffer.write(report.read_bytes())
        return result.returncode


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
