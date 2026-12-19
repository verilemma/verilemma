#!/usr/bin/python3 -I
"""Run one trusted Cargo project harness in a pinned Linux container."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from types import ModuleType

TARGET = "x86_64-unknown-linux-gnu"


def helper(name, expected):
    path = Path(__file__).with_name(name + ".py")
    source = path.read_bytes()
    if hashlib.sha256(source).hexdigest() != expected:
        raise ValueError(f"unexpected helper digest: {name}")
    module = ModuleType(name)
    module.__file__ = str(path)
    exec(compile(source, str(path), "exec"), module.__dict__)
    return module


worker = helper("worker", "3025542ed4f8930307c25f5320ca5681c31d21dc40dc6b43a3b5e633e5ec8780")
project = helper("project_worker", "91277f2efea792e2e0007488fdd77512118255292985d2ccee350e74843b02ac")

# Keep the exported JSON separate from build diagnostics and the host filesystem.
RUN = r"""
import os, subprocess, sys
from pathlib import Path

root = Path("/input")
if not (root / "Cargo.lock").is_file() or not os.statvfs(root).f_flag & os.ST_RDONLY:
    raise SystemExit("expected read-only project with Cargo.lock")
report = Path("/tmp/result.json")
result = subprocess.run([*sys.argv[1:], str(report)], cwd=root, stdout=sys.stderr)
if report.is_file():
    sys.stdout.buffer.write(report.read_bytes())
sys.exit(result.returncode)
"""


def stage(snapshot, parent):
    # The host snapshot is private. Allow the container UID to traverse only
    # its disposable copy inside a separate private parent directory.
    if not (snapshot / "Cargo.lock").is_file():
        raise ValueError("missing Cargo.lock")
    source = parent / "input"
    source.mkdir()
    source.chmod(0o755)
    for item in snapshot.rglob("*"):
        dest = source / item.relative_to(snapshot)
        if item.is_symlink():
            raise ValueError("symlink in snapshot")
        if item.is_dir():
            dest.mkdir()
            dest.chmod(0o755)
        elif item.is_file():
            shutil.copyfile(item, dest)
            dest.chmod(0o644 | (item.stat().st_mode & 0o111))
        else:
            raise ValueError("unsupported snapshot entry")
    return source


def docker_args(args, parent):
    if len(args) < 2 or args[0] != "--image":
        raise ValueError("expected --image and pinned image ID")
    snapshot, target, command = project.invocation(args[2:])
    if target != TARGET:
        raise ValueError("Linux worker target mismatch")
    source = stage(Path(snapshot), parent)
    # Bound container lifetime even if the coordinating process disappears.
    inner = ["timeout", "-k", "5s", "145s", "python3", "-I", "-c", RUN, *command]
    create = worker.create_args(args[1], "workspace", inner, source)
    return ["docker", "run", "--rm", *create[4:]]


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        result = subprocess.run(docker_args(sys.argv[1:], Path(tmp).resolve()))
        sys.exit(result.returncode)
