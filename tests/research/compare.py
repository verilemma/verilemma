"""Compare two independently checked claims over the same pair of bytes."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from theorem import HERE, check

ROOT = HERE.parents[1]
TARGET = "aarch64-apple-darwin"


def kani():
    with tempfile.TemporaryDirectory() as tmp:
        project = Path(tmp) / "byte"
        shutil.copytree(HERE / "byte", project)
        lib = project / "src/lib.rs"
        pins = json.loads((HERE / "extraction.json").read_text())
        if hashlib.sha256(lib.read_bytes()).hexdigest() != pins["src/lib.rs"]:
            raise ValueError("changed addition model")
        harness = (HERE / "sum_harness.rs").read_bytes()
        if hashlib.sha256(harness).hexdigest() != "2024f807e8f7abd66332dba6663a950f3dae7b747b958439869d79d7a6604c40":
            raise ValueError("changed comparison harness")
        with lib.open("ab") as file:
            file.write(harness)
        env = os.environ.copy()
        env.setdefault("VERILEMMA_KANI_HOME", str(ROOT / "target/kani-host"))
        report = subprocess.check_output([
            sys.executable, ROOT / "scripts/kani/project_worker.py", project,
            "byte-claim", "exact_sum", "1", TARGET,
        ], env=env, timeout=120)
    data = json.loads(report)
    result, = data["verification_results"]["results"]
    if (data["metadata"]["target"] != TARGET or result["harness_id"] != "exact_sum"
            or result["status"] != "Success"):
        raise ValueError("unexpected Kani result")
    checks = result["checks"]
    expected = {("assertion", '"exact widened sum"', "Success"),
                ("cover", "maximum pair", "Satisfied")}
    actual = {(c["category"], c["description"], c["status"]) for c in checks
              if c["function"] == "exact_sum"}
    if not expected <= actual or any(c["status"] not in ("Success", "Satisfied") for c in checks):
        raise ValueError("missing or incomplete Kani checks")
    return len(checks)


if __name__ == "__main__":
    print(check(), "and exact_sum agree on 256 x 256 inputs,", kani(), "Kani checks")
