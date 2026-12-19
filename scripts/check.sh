#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
python3 scripts/check_tasks.py
python3 -B -m unittest discover -s scripts/kani
sh scripts/test-ocip.sh
python3 -B -m unittest discover -s scripts/ci
python3 -B -m unittest discover -s scripts/release
python3 -B -m unittest discover -s tests/research
