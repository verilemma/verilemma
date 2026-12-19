#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cargo fmt --all -- --check
# Compile domain rules in isolation so they cannot import sibling modules or dependencies.
mkdir -p target
rustc --edition=2024 --crate-type lib --emit=metadata -o target/verilemma_core.rmeta crates/verilemma/src/core/mod.rs
cargo check --locked -p verilemma --no-default-features --all-targets
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
python3 scripts/check_tasks.py
python3 -B -m unittest discover -s scripts/kani
sh scripts/test-ocip.sh
python3 -B -m unittest discover -s scripts/ci
python3 -B -m unittest discover -s scripts/release
python3 -B -m unittest discover -s tests/research
