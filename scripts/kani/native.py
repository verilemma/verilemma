"""Run only the trusted arithmetic fixture on a pinned macOS host, without Docker."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from baseline import INVENTORY, validate_inventory
from provision import MAC, VERSION
from smoke import CASES, command, validate, check_export
from worker import FIXTURE


def environment(root):
    return {
        "HOME": str(root),
        "PATH": f"{root}/kani-{VERSION}/bin:{root}/toolchain/bin:/usr/bin:/bin",
        "DYLD_LIBRARY_PATH": str(root / "toolchain" / "lib"),
        "CARGO_NET_OFFLINE": "true",
    }


def capture(case, env, output, extra_source="", extra_args=(), label=None):
    label = label or case
    with tempfile.TemporaryDirectory() as tmp:
        args = command(case, extra_source, extra_args)
        args[0] = sys.executable
        args[2] = args[2].replace('Path("/input")', f"Path({str(FIXTURE)!r})")
        result = subprocess.run(args, env=env, cwd=tmp, capture_output=True, timeout=180)
        for stream in ("stdout", "stderr"):
            (output / f"{label}.{stream}").write_bytes(getattr(result, stream))
        (output / f"{label}.exit").write_text(str(result.returncode) + "\n")
        if not result.stdout:
            raise RuntimeError(result.stderr.decode(errors="replace"))
        return result.returncode, result.stdout, result.stderr.decode()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--toolchain", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    env = environment(args.toolchain.resolve(strict=True))
    versions = subprocess.check_output([sys.executable, "-c", INVENTORY], env=env, timeout=30)
    validate_inventory(json.loads(versions), MAC)
    args.output.mkdir(parents=True, exist_ok=False)
    (args.output / "versions.json").write_bytes(versions)
    summary = {}
    for case in CASES:
        code, report, log = capture(case, env, args.output)
        validate(case, code, log)
        check_export(MAC, case, code, args.output / f"{case}.stdout")
        summary[case] = "expected failure" if case == "negative_control" else "successful"
        print(f"{case}: expected result observed (exit {code})")
    (args.output / "summary.json").write_text(json.dumps(summary, indent=2))


if __name__ == "__main__":
    main()
