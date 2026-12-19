#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
suite=tests/fixtures/ocip/suite.rs
rustfmt --edition 2024 --check "$suite"
mkdir -p target
work=$(mktemp -d target/ocip.XXXXXXXX)
trap 'rm -f "$work/suite"; rmdir "$work"' EXIT
rustc --edition 2024 --test -D warnings "$suite" -o "$work/suite"
"$work/suite"
fuzz=tests/fixtures/ocip/fuzz.rs
rustfmt --edition 2024 --check "$fuzz"
rustc --edition 2024 --test -D warnings "$fuzz" -o "$work/suite"
"$work/suite" saved_frames
