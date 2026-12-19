"""Run two arithmetic proofs and a named negative control in separate workers."""
import argparse
import json
from pathlib import Path
import re
import subprocess

from baseline import prepare
from worker import execute, ROOT
from provision import LINUX

CASES = ("exact_sum", "overflow", "negative_control")
MARKER = "VL_EXPECTED_OVERFLOW_FAILURE"

# Build a dependency-free fixture in private scratch space. Keep the two
# positive harnesses byte-identical to their reviewed source.
STAGE = r'''
from pathlib import Path
import shutil, sys

root = Path.cwd()
src = root / "src"
src.mkdir()
for name in ("lib.rs", "verification.rs"):
    shutil.copyfile(Path("/input") / name, src / name)
(root / "Cargo.toml").write_text("""
[workspace]
[package]
name = "minimal-arithmetic"
version = "0.0.0"
edition = "2024"
[lints.rust]
unexpected_cfgs = { level = "warn", check-cfg = ['cfg(kani)'] }
""")
if sys.argv[1] == "negative_control":
    with (src / "verification.rs").open("a") as f:
        f.write("""
#[kani::proof]
fn negative_control() {
    assert!(add(u8::MAX, 1).is_some(), "VL_EXPECTED_OVERFLOW_FAILURE");
}
""")
'''


def command(case, extra_source="", extra_args=()):
    if case not in CASES and not extra_source:
        raise ValueError("unknown fixture")
    return ["python3", "-c", STAGE + """
import subprocess
if sys.argv[2]:
    with (src / "verification.rs").open("a") as f:
        f.write(sys.argv[2])
args = ["cargo", "kani", "--default-unwind", "1", "--exact",
        "--harness", "verification::" + sys.argv[1],
        "-Z", "unstable-options", "--export-json", "result.json", *sys.argv[3:]]
result = subprocess.run(args, stdout=sys.stderr)
if Path("result.json").is_file():
    sys.stdout.buffer.write(Path("result.json").read_bytes())
sys.exit(result.returncode)
""", case, extra_source, *extra_args]


def validate(case, status, output):
    """Smoke expectations only. Do not normalize these logs into proof evidence."""
    if case not in CASES or not re.search(r"\bverification::" + case + r"\b", output):
        raise ValueError(f"{case}: harness identity missing")
    results = re.findall(r"(?m)^\s*VERIFICATION:-\s*(\S+)\s*$", output)
    if case == "negative_control":
        if status != 1 or results != ["FAILED"] or not re.search(
                r"Status:\s*FAILURE\s+-\s*Description:[^\n]*" + MARKER, output):
            raise ValueError("negative control did not fail for the expected assertion")
    elif status != 0 or results != ["SUCCESSFUL"] or "Status: FAILURE" in output:
        raise ValueError(f"{case}: expected exactly one successful verification")


def check_export(target, case, status, path):
    # Decode on the host, outside the container that produced the observation.
    subprocess.run(["cargo", "run", "--quiet", "--locked", "-p", "verilemma-kani",
                    "--", target, case, str(status), path.resolve()], cwd=ROOT,
                   check=True, timeout=180)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path)
    output = parser.parse_args().output.resolve()
    try:
        image = prepare(output)
    except (OSError, subprocess.SubprocessError, RuntimeError, ValueError) as error:
        if isinstance(error, subprocess.CalledProcessError) and error.stderr:
            print(error.stderr.decode(errors="replace"))
        raise SystemExit(f"Worker preparation failed: {error}") from error
    summary = {}
    for case in CASES:
        try:
            status = execute(image, command(case), output, case)
            log = (output / f"{case}.stderr").read_text()
            check_export(LINUX, case, status, output / f"{case}.stdout")
            print(log, flush=True)
            validate(case, status, log)
            summary[case] = "expected failure" if case == "negative_control" else "successful"
        except (OSError, subprocess.SubprocessError, RuntimeError, ValueError) as error:
            summary[case] = f"error: {error}"
        (output / "summary.json").write_text(json.dumps(summary, indent=2))
    print(json.dumps(summary, indent=2))
    if any(value.startswith("error:") for value in summary.values()):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
