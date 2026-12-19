"""Check only the reviewed standalone theorem using a fresh Lean process."""
import hashlib
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
LEAN = HERE.parents[1] / "target/research/lean-4.37.1-darwin_aarch64/bin/lean"
PIN = "2900c074136e69ccf22654e49b6d432a9972084135230fde62079967cf2844dd"
EXPECTED = "'Verilemma.exactSum' depends on axioms: [propext, Classical.choice, Quot.sound]"


def reviewed(source):
    if hashlib.sha256(source).hexdigest() != PIN:
        raise ValueError("unreviewed theorem source")
    return source


def audit(output):
    if output.splitlines() != [EXPECTED]:
        raise ValueError("unexpected theorem identity, diagnostics or axiom dependencies")


def check():
    source = reviewed((HERE / "ByteSum.lean").read_bytes())
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / "ByteSum.lean"
        path.write_bytes(source)
        result = subprocess.run([LEAN, "-o", "ByteSum.olean", path.name], cwd=tmp,
                                env={"PATH": "/usr/bin:/bin"}, check=True,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                text=True, timeout=60)
        audit(result.stdout)
        if not path.with_suffix(".olean").is_file():
            raise ValueError("missing compiled module")
    return "Verilemma.exactSum"


if __name__ == "__main__":
    print(check())
