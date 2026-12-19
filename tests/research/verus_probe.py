"""Capture experimental Verus diagnostics over three trusted fixtures."""
import hashlib
import json
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent
VERUS = HERE.parents[1] / "target/research/verus-arm64-macos/verus"
PIN = "4d54592ce72ec9f0c276bc8003f0c4253e8c5b05dc41d428a81c956282a0f018"


def classify(source, code, summary, diagnostics):
    if (code == 0 and summary.strip() == "verification results:: 1 verified, 0 errors"
            and not diagnostics and hashlib.sha256(source).hexdigest() == PIN):
        return "verified"
    if code == 1 and summary.strip() == "verification results:: 0 verified, 1 errors":
        for line in diagnostics.splitlines():
            record = json.loads(line)
            if record["level"] == "error" and record["message"] == "postcondition not satisfied":
                span, = [span for span in record["spans"] if span["is_primary"]]
                return f"failed postcondition at line {span['line_start']}"
    return "rejected"


if __name__ == "__main__":
    for name, expected in [("sum", "verified"), ("wrong", "failed postcondition at line 5"),
                           ("trusted", "rejected")]:
        path = HERE / "verus" / (name + ".rs")
        run = subprocess.run([VERUS, "--crate-type=lib", "--error-format=json", path],
                             text=True, capture_output=True, timeout=60)
        result = classify(path.read_bytes(), run.returncode, run.stdout, run.stderr)
        if result != expected or (name == "trusted" and
                                  (run.returncode or "0 verified, 0 errors" not in run.stdout)):
            raise ValueError((result, run.stdout, run.stderr))
        print(name, result)
