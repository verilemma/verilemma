"""Linux Docker smoke runner for the fixed, trusted arithmetic fixture."""
import json
from pathlib import Path
import re
import subprocess
import uuid

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = ROOT / "examples" / "minimal-arithmetic" / "src"

# Read-only mount flags are checked independently of file ownership.
ISOLATION_PROBE = r"""
import errno, os, socket
from pathlib import Path

def require(condition, message):
    if not condition:
        raise SystemExit(message)

require(os.geteuid() != 0, "unexpected root user")
require(Path("/input/lib.rs").is_file(), "missing fixture")
for path in ("/", "/input"):
    require(os.statvfs(path).f_flag & os.ST_RDONLY, path + " is writable")
try:
    Path("/input/forbidden").open("xb").close()
except OSError as error:
    if error.errno not in (errno.EROFS, errno.EACCES):
        raise
else:
    raise SystemExit("input write succeeded")
Path("/tmp/scratch").write_text("ok")
require({name for _, name in socket.if_nameindex()} == {"lo"}, "unexpected network interface")
with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as sock:
    require(sock.connect_ex(("192.0.2.1", 9)) in (errno.ENETUNREACH, errno.EHOSTUNREACH),
            "outbound route exists")
print("non-root, read-only root and input, writable scratch, loopback only")
"""


def create_args(image, name, command):
    if not re.fullmatch(r"sha256:[0-9a-f]{64}", image):
        raise ValueError("expected an immutable local image ID")
    if FIXTURE.resolve() != FIXTURE or "," in str(FIXTURE):
        raise ValueError("invalid input mount")
    return [
        "docker", "create", "--name", name, "--platform", "linux/amd64",
        "--pull=never", "--network", "none", "--read-only",
        "--user", "10001:10001", "--cap-drop", "ALL",
        "--security-opt", "no-new-privileges=true",
        "--mount", f"type=bind,src={FIXTURE},dst=/input,readonly",
        "--tmpfs", "/tmp:rw,nosuid,nodev,size=1024m,mode=1777",
        "--workdir", "/tmp", "--env", "CARGO_NET_OFFLINE=true",
        "--env", "CARGO_TARGET_DIR=/tmp/target", "--env", "CARGO_HOME=/tmp/cargo",
        image, *command,
    ]


def execute(image, command, output, label, timeout=180):
    """Keep logs outside the worker. A Docker failure never counts as a proof."""
    name = "verilemma-" + uuid.uuid4().hex
    args = create_args(image, name, command)
    output.mkdir(parents=True, exist_ok=True)
    (output / (label + ".command.json")).write_text(json.dumps(args))
    try:
        subprocess.run(args, check=True, capture_output=True, timeout=30)
        with (output / (label + ".stdout")).open("wb") as stdout, (output / (label + ".stderr")).open("wb") as stderr:
            subprocess.run(["docker", "start", "-a", name], stdout=stdout, stderr=stderr,
                           timeout=timeout, check=False)
        state = json.loads(subprocess.check_output(
            ["docker", "inspect", "--format", "{{json .State}}", name], timeout=15))
        (output / (label + ".state.json")).write_text(json.dumps(state, indent=2))
        if state["Status"] != "exited" or state["Error"] or state["OOMKilled"]:
            raise RuntimeError(f"{label}: invalid worker state {state}")
        return state["ExitCode"]
    finally:
        subprocess.run(["docker", "rm", "-f", name], capture_output=True, timeout=20, check=False)


def isolation_check(image, output):
    if execute(image, ["python3", "-c", ISOLATION_PROBE], output, "isolation", 30) != 0:
        raise RuntimeError("isolation probe failed")
