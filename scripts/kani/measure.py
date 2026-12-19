"""Measure trusted fixture runs inside a fresh pinned Linux Kani image."""
import json
import os
from pathlib import Path
import resource
import subprocess
import time

os.environ.update(CARGO_TARGET_DIR="/tmp/build", CARGO_HOME="/tmp/cargo", CARGO_NET_OFFLINE="true")
os.chdir("/input")
if Path("/tmp/build").exists():
    raise ValueError("expected a cold build directory")
for mode in ("cold", "warm"):
    for package, entry in (("demo-counter", "proofs::monotone"),
                           ("demo-limits", "proofs::upper_bound")):
        output = Path(f"/tmp/{mode}-{package}.json")
        start = time.monotonic()
        process = subprocess.Popen([
            "cargo", "kani", "--package", package, "--features", "proofs",
            "--exact", "--harness", entry, "--default-unwind", "1",
            "-Z", "unstable-options", "--export-json", str(output),
        ], stdout=subprocess.DEVNULL)
        _, status, usage = os.wait4(process.pid, 0)
        duration = time.monotonic() - start
        process.returncode = os.waitstatus_to_exitcode(status)
        if process.returncode:
            raise SystemExit(process.returncode)
        data = json.loads(output.read_bytes())
        result, = data["verification_results"]["results"]
        if (result["harness_id"] != entry or result["status"] != "Success"
                or data["metadata"]["target"] != "x86_64-unknown-linux-gnu"
                or not any(c["status"] == "Satisfied" for c in result["checks"])):
            raise ValueError("unexpected verification result")
        print(mode, package, f"{duration:.3f}s", usage.ru_maxrss, "KiB peak RSS", flush=True)
