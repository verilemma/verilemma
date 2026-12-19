#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mkdir -p target
work=$(mktemp -d target/fuzz.XXXXXXXX)
trap 'rm -f "$work/fuzz"; rmdir "$work"' EXIT
rustc --edition 2024 -D warnings -O tests/fixtures/ocip/fuzz.rs -o "$work/fuzz"
"$work/fuzz" "${1:-600}"
