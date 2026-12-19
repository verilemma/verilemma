"""Build the candidate Kani worker and capture its actual tool inventory."""
import json
from pathlib import Path
import re
import subprocess
import tempfile

from worker import execute, isolation_check, resource_check

KANI_VERSION = "0.68.0"
NIGHTLY = "nightly-2026-08-21"
DOCKERFILE = Path(__file__).with_name("Dockerfile")

INVENTORY = r"""
import hashlib, json, os, shutil, subprocess, sys
from pathlib import Path

def version(command):
    return subprocess.check_output(command, text=True).strip()

def identity(path):
    path = Path(path).resolve(strict=True)
    h = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(chunk)
    return {"path": str(path), "sha256": h.hexdigest()}

def bundled(name):
    matches = [p for p in Path(os.environ["KANI_HOME"]).rglob(name) if p.is_file()]
    if len(matches) != 1:
        raise SystemExit(f"expected exactly one {name}, found {matches}")
    return matches[0]

rustc = version(["rustup", "which", "--toolchain", sys.argv[1], "rustc"])
cbmc = bundled("cbmc")
print(json.dumps({
    "kani": version(["cargo", "kani", "--version"]),
    "rustc": version(["rustup", "run", sys.argv[1], "rustc", "-Vv"]),
    "cbmc": version([str(cbmc), "--version"]),
    "tools": {
        "cargo-kani": identity(shutil.which("cargo-kani")),
        "kani-compiler": identity(bundled("kani-compiler")),
        "rustc": identity(rustc),
        "cbmc": identity(cbmc),
    },
}))
"""


def validate_inventory(data):
    if not re.search(r"(?<![\w.])" + re.escape(KANI_VERSION) + r"(?![\w.+-])", data["kani"]):
        raise ValueError("unexpected Kani version")
    if "nightly" not in data["rustc"] or not data["cbmc"].strip():
        raise ValueError("missing compiler or CBMC version")
    for tool in ("cargo-kani", "kani-compiler", "rustc", "cbmc"):
        if not re.fullmatch("[0-9a-f]{64}", data["tools"][tool]["sha256"]):
            raise ValueError(f"invalid digest for {tool}")


def prepare(output):
    output.mkdir(parents=True, exist_ok=False)
    with tempfile.TemporaryDirectory() as tmp:
        iid = Path(tmp) / "image"
        subprocess.run(["docker", "build", "--platform", "linux/amd64", "--iidfile", str(iid),
                        "--build-arg", f"KANI_VERSION={KANI_VERSION}", "-"],
                       input=DOCKERFILE.read_bytes(), check=True, timeout=1200)
        image = iid.read_text().strip()
    (output / "image.txt").write_text(image + "\n")
    isolation_check(image, output)
    resource_check(image, output)
    if execute(image, ["python3", "-c", INVENTORY, NIGHTLY], output, "versions", 60):
        raise RuntimeError("could not inventory Kani worker")
    inventory = json.loads((output / "versions.stdout").read_bytes())
    validate_inventory(inventory)
    print(json.dumps(inventory, indent=2))
    return image
