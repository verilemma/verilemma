#!/bin/sh
# Trusted Apple Silicon checkout with a provisioned Kani host.
set -eu
cd "$(dirname "$0")/.."
mkdir -p target
work=$(mktemp -d "$PWD/target/install.XXXXXXXX")
cargo install --locked --path crates/cargo-verilemma --root "$work" --debug
export PATH="$work/bin:$PATH"
export VERILEMMA_CLI="$work/bin/cargo-verilemma"
for project in minimal-arithmetic bounded-counter feature-workspace; do
    cargo verilemma plan --manifest-path "examples/$project/verilemma.toml" \
        --contracts "examples/$project/contracts.lock" --profile ci
done
cargo verilemma kani-smoke --native-toolchain target/kani-host --output "$work/arithmetic"
sh scripts/kani/test-project.sh
sh scripts/kani/test-workspace.sh
