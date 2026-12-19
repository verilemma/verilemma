#!/bin/sh
# Run only the reviewed fixture in a fresh directory.
set -eu
cd "$(dirname "$0")/../.."
root="$PWD/target/research"
export PATH="$root:$PATH" CARGO_NET_OFFLINE=true
export RUSTUP_TOOLCHAIN=nightly-2026-11-25
cargo hax --version | grep -Fx 'commit=c11a456ec29ac39154cd5e98bc5a9dab26496b39' >&2
work=$(mktemp -d "$root/run.XXXXXXXX")
cp -R tests/research/byte/. "$work"
cd "$work"
python3 - "$root" <<'PY'
import json
from pathlib import Path
import sys

pin = Path("hax.toml")
text = pin.read_text()
for tool in ("charon", "aeneas"):
    binary = Path(sys.argv[1]) / tool / tool
    line, = [row for row in text.splitlines() if row.startswith(tool + " = ")]
    text = text.replace(line, tool + " = { path = " + json.dumps(str(binary)) + " }")
pin.write_text(text)
PY
cargo hax into -v lean --charon-args=--sysroot=default >&2
test -s proofs/lean/llbc/byte_claim.llbc
test -s proofs/lean/ByteClaim/Extraction/Funs.lean
printf '%s\n' "$work"
