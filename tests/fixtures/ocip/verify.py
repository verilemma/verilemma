"""Reproduce bounded fixture observations separately from production gate evidence."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
TARGET = "aarch64-apple-darwin"
CLAIMS = {
    "session::release::authorization": ("P09 strict release", [
        "permitted output", "withheld output", "discarded output",
    ]),
    "envelope::incremental::splits": ("P07 split equivalence", [
        "partial header", "partial payload and suffix",
    ]),
    "session::transition": ("exact session transition", [
        "exact capacity", "empty chunk", "closed input", "misordered", "offset overflow",
    ]),
    "envelope::framing": ("P01-P04 framing", [
        "P01 full bounded body", "P02 short header", "P02 short body",
        "P03 payload and suffix", "P04 maximum length rejected",
        "P04 maximum length incomplete",
    ]),
}


def run(harness, source=HERE):
    assertion, covers = CLAIMS[harness]
    env = os.environ.copy()
    env.setdefault("VERILEMMA_KANI_HOME", str(ROOT / "target/kani-host"))
    proc = subprocess.run([
        sys.executable, ROOT / "scripts/kani/project_worker.py", source,
        "ocip-fixture", harness, "10", TARGET,
    ], cwd=ROOT, env=env, stdout=subprocess.PIPE, timeout=180)
    data = json.loads(proc.stdout)
    result, = data["verification_results"]["results"]
    if result["harness_id"] != harness or data["metadata"]["target"] != TARGET:
        raise ValueError("unexpected run identity")
    return proc, data, result


def record(harness):
    proc, data, result = run(harness)
    proc.check_returncode()
    assertion, covers = CLAIMS[harness]
    checks = result["checks"]
    found = [c["description"] for c in checks if c["category"] == "cover"]
    claims = [c for c in checks if c["function"] == harness
              and c["category"] == "assertion" and c["description"] == json.dumps(assertion)]
    if (result["status"] != "Success" or sorted(found) != sorted(covers)
            or len(claims) != 1 or claims[0]["status"] != "Success"):
        raise ValueError("missing claim or unexpected coverage")
    for check in checks:
        if check["category"] == "cover":
            valid = check["function"] == harness and check["status"] == "Satisfied"
        else:
            valid = check["status"] == "Success" or (
                check["status"] == "Unreachable"
                and check["function"].startswith(("std::", "core::"))
                and check["category"] != "unwind")
        if not valid:
            raise ValueError(check)
    module, name = harness.split("::")[-2:]
    raw = ROOT / "target" / (name + ".kani.json")
    raw.write_bytes(proc.stdout)
    summary = {
        "harness": harness, "unwind": 10, "target": TARGET,
        "kani": data["metadata"]["kani_version"],
        "module_sha256": hashlib.sha256((HERE / (module + ".rs")).read_bytes()).hexdigest(),
        "raw_sha256": hashlib.sha256(proc.stdout).hexdigest(),
        "assertion": assertion, "satisfied": sorted(found),
        "counts": data["property_details"][0]["property_details"],
    }
    print(json.dumps(summary, indent=2))


if __name__ == "__main__":
    record(sys.argv[1])
