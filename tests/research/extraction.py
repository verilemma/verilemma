"""Recognize only the reviewed byte fixture output. Never report theorem success."""
import hashlib
import json
from pathlib import Path
import sys


def validate(root, expected):
    actual = {}
    for name in ("proofs/lean", "src"):
        directory = root / name
        for file in [directory, *directory.rglob("*")]:
            if file.is_symlink():
                raise ValueError("unexpected link")
            if file.is_file():
                actual[file.relative_to(root).as_posix()] = hashlib.sha256(file.read_bytes()).hexdigest()
    if not expected or actual != expected:
        raise ValueError("incomplete or changed extraction")
    return "extracted-only"


if __name__ == "__main__":
    pins = json.loads(Path(__file__).with_name("extraction.json").read_text())
    print(validate(Path(sys.argv[1]), pins))
