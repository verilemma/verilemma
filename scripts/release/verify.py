"""Verify a signed checksum list against an independently supplied file set."""
import argparse
import hashlib
from pathlib import Path
import re
import subprocess

NAMESPACE = "verilemma-release"


def manifest(directory, names):
    if not names or len(set(names)) != len(names):
        raise ValueError("expected unique artifact names")
    lines = []
    for name in sorted(names):
        if not re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9_.+-]*", name):
            raise ValueError("invalid artifact name")
        path = directory / name
        if path.is_symlink() or not path.is_file():
            raise ValueError("expected regular artifact")
        digest = hashlib.sha256()
        with path.open("rb") as file:
            for chunk in iter(lambda: file.read(1024 * 1024), b""):
                digest.update(chunk)
        lines.append(f"{digest.hexdigest()}  {name}\n")
    return "".join(lines).encode("ascii")


def verify(directory, names, signers, identity):
    content = (directory / "SHA256SUMS").read_bytes()
    subprocess.run(["ssh-keygen", "-Y", "verify", "-f", signers, "-I", identity,
                    "-n", NAMESPACE, "-s", directory / "SHA256SUMS.sig"],
                   input=content, check=True, capture_output=True, timeout=15)
    if content != manifest(directory, names):
        raise ValueError("unexpected checksum list or artifact content")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("signers", type=Path)
    parser.add_argument("identity")
    parser.add_argument("names", nargs="+")
    args = parser.parse_args()
    verify(args.directory, args.names, args.signers, args.identity)
