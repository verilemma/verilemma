"""Freeze Kani JSON exports for parser tests on a pinned macOS arm64 host."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys

from baseline import INVENTORY, validate_inventory
from native import environment, capture
from provision import MAC, VERSION, digest
from smoke import CASES, validate
from worker import FIXTURE

CONTROLS = {
    "unreachable_cover": """
#[kani::proof]
fn unreachable_cover() {
    let a: u8 = kani::any();
    kani::cover!(add(a, 0).is_none(), "VL_IMPOSSIBLE");
    assert!(add(a, 0).is_some());
}
""",
    "insufficient_unwind": """
#[kani::proof]
fn insufficient_unwind() {
    let n: u8 = kani::any();
    let mut i = 0;
    while i < n { i += 1; }
    assert!(i == n);
}
""",
    "timeout": "",
}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--toolchain", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    env = environment(args.toolchain.resolve(strict=True))
    versions = json.loads(subprocess.check_output([sys.executable, "-c", INVENTORY], env=env, timeout=30))
    validate_inventory(versions, MAC)
    args.output.mkdir(parents=True, exist_ok=False)
    index = {"target": MAC, "kani": VERSION, "cbmc": versions["cbmc"],
             "rustc": versions["rustc"], "unwind": 1,
             "inputs": {p: digest(FIXTURE / p) for p in ("lib.rs", "verification.rs")},
             "runs": {}}
    for case in (*CASES, *CONTROLS):
        harness = "overflow" if case == "timeout" else case
        extra = ["--harness-timeout", "0s"] if case == "timeout" else []
        code, raw, log = capture(harness, env, args.output, CONTROLS.get(case, ""), extra, case)
        doc = json.loads(raw)
        if case in CASES:
            validate(case, code, log)
        elif case == "timeout":
            if code != 1 or doc["error_details"][0].get("exit_status") != "timeout":
                raise ValueError("timeout control did not time out")
        else:
            checks = doc["verification_results"]["results"][0]["checks"]
            wanted = ("cover", "Unsatisfiable") if case == "unreachable_cover" else ("unwind", "Failure")
            if not any((c["category"], c["status"]) == wanted for c in checks):
                raise ValueError(f"missing {wanted} observation")
        index["runs"][case] = {"exit": code, "harness": "verification::" + harness,
                               "sha256": hashlib.sha256(raw).hexdigest()}
        print(case, code)
    (args.output / "index.json").write_text(json.dumps(index, indent=2) + "\n")


if __name__ == "__main__":
    main()
