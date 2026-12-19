#!/bin/sh
# The caller supplies the reviewed worker pin and target-specific configuration.
set -eu
cd "$(dirname "$0")/../.."
export VERILEMMA_KANI_HOME="${VERILEMMA_KANI_HOME:-$PWD/target/kani-host}"
cargo build --locked -p cargo-verilemma
cli="$PWD/target/debug/cargo-verilemma"
project="$PWD/examples/feature-workspace"
worker="$PWD/scripts/kani/project_worker.py"
pin=91277f2efea792e2e0007488fdd77512118255292985d2ccee350e74843b02ac
target=aarch64-apple-darwin
prefix=""
work=$(mktemp -d "$PWD/target/workspace.XXXXXXXX")
echo "Evidence directory: $work/store"
for profile in ci quick; do
    id=$(python3 -c 'import secrets; print(secrets.token_hex(16))')
    set -- --manifest-path "$project/${prefix}verilemma.toml" --contracts "$project/${prefix}contracts.lock" \
        --profile "$profile" --worker "$worker" --worker-sha256 "$pin" --target "$target" \
        --store "$work/store" --run-id "$id"
    "$cli" check "$@" >"$work/$profile"
    cat "$work/$profile"
    digest=$(awk '/^run /{print $2}' "$work/$profile")
    "$cli" gate "$@" --run "$digest"
done
grep -q '^2 bounded obligations passed' "$work/ci"
grep -q '^1 bounded obligations passed' "$work/quick"
