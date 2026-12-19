"""Build a locked Kani worker and check runtime tools against the release inventory."""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

from provision import LINUX, LOCK, VERSION
from worker import execute, isolation_check, resource_check

INVENTORY = r"""
import hashlib, json, shutil, subprocess
from pathlib import Path

def version(*command):
    return subprocess.check_output(command, text=True).strip()

def identity(name):
    path = Path(shutil.which(name)).resolve(strict=True)
    h = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(chunk)
    return {"path": str(path), "sha256": h.hexdigest()}

print(json.dumps({
    "kani": version("cargo", "kani", "--version"),
    "rustc": version("rustc", "-Vv"),
    "cbmc": version("cbmc", "--version"),
    "tools": {name: identity(name) for name in ("kani-driver", "kani-compiler", "rustc", "cbmc")},
}))
"""


def validate_inventory(data, target=LINUX):
    if data["kani"] != f"Kani Rust Verifier {VERSION} (cargo plugin)\nCBMC 6.11.0":
        raise ValueError("unexpected Kani version")
    if "rustc 1.100.0-nightly (8925ea358 2026-08-20)" not in data["rustc"].splitlines():
        raise ValueError("unexpected Rust compiler")
    if f"host: {target}" not in data["rustc"].splitlines():
        raise ValueError("unexpected target")
    if data["cbmc"].split()[0:1] != ["6.11.0"]:
        raise ValueError("unexpected CBMC version")
    for tool, expected in LOCK[target]["binaries"].items():
        if data["tools"][tool]["sha256"] != expected:
            raise ValueError(f"digest mismatch for {tool}")


def prepare(output):
    output.mkdir(parents=True, exist_ok=False)
    with tempfile.TemporaryDirectory() as tmp:
        context = Path(tmp) / "context"
        context.mkdir()
        for filename in ("Dockerfile", "provision.py", "toolchains.json"):
            shutil.copyfile(Path(__file__).with_name(filename), context / filename)
        iid = Path(tmp) / "image"
        subprocess.run(["docker", "build", "--platform", "linux/amd64", "--iidfile", str(iid),
                        context], check=True, timeout=1200)
        image = iid.read_text().strip()
    (output / "image.txt").write_text(image + "\n")
    isolation_check(image, output)
    resource_check(image, output)
    if execute(image, ["python3", "-c", INVENTORY], output, "versions", 60):
        raise RuntimeError("could not inventory Kani worker")
    inventory = json.loads((output / "versions.stdout").read_bytes())
    validate_inventory(inventory)
    print(json.dumps(inventory, indent=2))
    return image
