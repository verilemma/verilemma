"""Linux Docker isolation options and arithmetic smoke runner."""
import json
from pathlib import Path
import re
import subprocess
import uuid

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = ROOT / "examples" / "minimal-arithmetic" / "src"

INTERFACE_CHECK = r"""
# Linux may expose dormant tunnel devices even in a network-none namespace.
active = set()
for _, interface in socket.if_nameindex():
    info = Path("/sys/class/net") / interface
    if int((info / "flags").read_text(), 16) & 1:  # IFF_UP
        active.add(interface)
    elif interface != "lo":
        if (info / "operstate").read_text().strip() != "down":
            raise SystemExit("unexpected device state")
if active != {"lo"}:
    raise SystemExit(f"unexpected active interfaces: {active}")
"""

# Read-only mount flags are checked independently of file ownership.
ISOLATION_PROBE = r"""
import errno, os, socket
from pathlib import Path

def require(condition, message):
    if not condition:
        raise SystemExit(message)

require((os.geteuid(), os.getegid()) == (10001, 10001), "unexpected worker identity")
status = dict(line.split(":", 1) for line in Path("/proc/self/status").read_text().splitlines()
              if ":" in line)
require(status["NoNewPrivs"].strip() == "1", "privilege escalation is not disabled")
for key in ("CapEff", "CapPrm", "CapBnd"):
    require(int(status[key], 16) == 0, "unexpected capabilities: " + key)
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
""" + INTERFACE_CHECK + r"""
for row in Path("/proc/net/route").read_text().splitlines()[1:]:
    require(row.split()[0] == "lo", "non-loopback IPv4 route")
ipv6 = Path("/proc/net/if_inet6")
if ipv6.exists():
    for row in ipv6.read_text().splitlines():
        require(row.split()[-1] == "lo", "non-loopback IPv6 address")
    with socket.socket(socket.AF_INET6, socket.SOCK_DGRAM) as sock:
        require(sock.connect_ex(("2001:db8::1", 9)) in (errno.ENETUNREACH, errno.EHOSTUNREACH),
                "outbound IPv6 route exists")
with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as sock:
    require(sock.connect_ex(("192.0.2.1", 9)) in (errno.ENETUNREACH, errno.EHOSTUNREACH),
            "outbound route exists")
print("uid=gid=10001, no new privileges, zero capabilities, read-only root and input, writable scratch, loopback only")
"""


def create_args(image, name, command, source=FIXTURE, memory_mib=4096):
    if type(memory_mib) is not int or not 6 <= memory_mib <= 4096:
        raise ValueError("invalid worker memory budget")
    memory = f"{memory_mib}m"
    if not re.fullmatch(r"sha256:[0-9a-f]{64}", image):
        raise ValueError("expected an immutable local image ID")
    if source.resolve(strict=True) != source or not source.is_dir() or any(c in str(source) for c in ',"\r\n'):
        raise ValueError("invalid input mount")
    return [
        "docker", "create", "--name", name, "--platform", "linux/amd64",
        "--pull=never", "--network", "none", "--read-only",
        "--user", "10001:10001", "--cap-drop", "ALL",
        "--cpus", "2", "--memory", memory, "--memory-swap", memory, "--pids-limit", "256",
        "--security-opt", "no-new-privileges=true",
        "--mount", f"type=bind,src={source},dst=/input,readonly",
        "--tmpfs", "/tmp:rw,nosuid,nodev,size=1024m,mode=1777",
        "--workdir", "/tmp", "--env", "CARGO_NET_OFFLINE=true",
        "--env", "CARGO_TARGET_DIR=/tmp/target", "--env", "CARGO_HOME=/tmp/cargo",
        image, *command,
    ]


class ResourceFailure(RuntimeError):
    """The worker exceeded a kernel-enforced resource limit."""


def exit_code(label, state):
    if state["OOMKilled"]:
        raise ResourceFailure(f"{label}: memory limit exceeded")
    if state["Status"] != "exited" or state["Error"]:
        raise RuntimeError(f"{label}: invalid worker state {state}")
    return state["ExitCode"]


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
        return exit_code(label, state)
    finally:
        subprocess.run(["docker", "rm", "-f", name], capture_output=True, timeout=20, check=False)


def isolation_check(image, output):
    if execute(image, ["python3", "-c", ISOLATION_PROBE], output, "isolation", 30) != 0:
        raise RuntimeError("isolation probe failed")


RESOURCE_PROBE = r"""
import os
from pathlib import Path

cg = Path("/sys/fs/cgroup")
def limit(name):
    return (cg / name).read_text().strip()

quota, period = map(int, limit("cpu.max").split())
if period <= 0 or quota != 2 * period:
    raise SystemExit("CPU quota mismatch")
if int(limit("memory.max")) != 4 * 1024**3:
    raise SystemExit("memory limit mismatch")
if int(limit("memory.swap.max")) != 0:
    raise SystemExit("swap limit mismatch")
scratch = os.statvfs("/tmp")
if scratch.f_blocks * scratch.f_frsize != 1024**3:
    raise SystemExit("scratch capacity mismatch")
if int(limit("pids.max")) != 256:
    raise SystemExit("process limit mismatch")
print("cgroup v2: 2 CPUs, 4 GiB, no swap, 256 processes, 1 GiB scratch")
"""


def resource_check(image, output):
    if execute(image, ["python3", "-c", RESOURCE_PROBE], output, "resources", 30) != 0:
        raise RuntimeError("resource probe failed")
