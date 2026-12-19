"""Assemble unsigned review files from an exact Git commit. Never sign or publish."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile

from rehearse import PRIVATE, PUBLIC, ROOT, VERSION
from verify import manifest

PREFIX = f"verilemma-{VERSION}"


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


def check_inventory(data, version):
    local = [item for item in data["components"] if item["bom-ref"].startswith("workspace:")]
    if (len(local) != len(PUBLIC | PRIVATE) or any(item["version"] != version for item in local)
            or (PUBLIC | PRIVATE) != {item["name"] for item in local}):
        raise ValueError("unexpected workspace inventory")


def prepare(revision, output):
    if git("rev-parse", "HEAD") != revision or git("status", "--porcelain"):
        raise ValueError("expected a clean checkout at the supplied full commit ID")
    if output.exists():
        raise FileExistsError(output)
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=output.parent) as tmp:
        work = Path(tmp)
        files = work / "assets"
        files.mkdir()
        archive = files / f"{PREFIX}.tar.gz"
        git("archive", "--format=tar.gz", f"--prefix={PREFIX}/", f"--output={archive}", revision)
        with tarfile.open(archive) as tar:
            tar.extractall(work, filter="data")
        source = work / PREFIX
        env = dict(os.environ, CARGO_NET_OFFLINE="true")
        sbom = subprocess.check_output(
            [sys.executable, "-B", "scripts/release/inventory.py"], cwd=source, env=env)
        check_inventory(json.loads(sbom), VERSION)
        (files / f"{PREFIX}.cdx.json").write_bytes(sbom)
        (files / "REVISION").write_text(revision + "\n")
        shutil.copyfile(source / f"docs/releases/v{VERSION}.md", files / "RELEASE.md")
        subprocess.run([sys.executable, "-B", "scripts/release/rehearse.py", "--offline"],
                       cwd=source, env=env, check=True)
        names = [item.name for item in files.iterdir()]
        (files / "SHA256SUMS").write_bytes(manifest(files, names))
        files.rename(output)
    print(f"Unsigned candidate files: {output}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("revision", help="full Git commit ID of the reviewed checkout")
    parser.add_argument("output", type=Path, help="new directory for unsigned files")
    args = parser.parse_args()
    prepare(args.revision, args.output.resolve())
