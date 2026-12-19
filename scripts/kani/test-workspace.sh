#!/bin/sh
# Default to the native macOS example. Linux requires a previously probed image.
set -eu
cd "$(dirname "$0")/../.."
export VERILEMMA_KANI_HOME="${VERILEMMA_KANI_HOME:-$PWD/target/kani-host}"
if [ -n "${VERILEMMA_CLI:-}" ]; then
    cli="$VERILEMMA_CLI"
else
    cargo build --locked -p cargo-verilemma
    cli="$PWD/target/debug/cargo-verilemma"
fi
project="$PWD/examples/feature-workspace"
worker="$PWD/scripts/kani/project_worker.py"
pin=91277f2efea792e2e0007488fdd77512118255292985d2ccee350e74843b02ac
target=aarch64-apple-darwin
prefix=""
case "$#" in
    0) work=$(mktemp -d "$PWD/target/workspace.XXXXXXXX") ;;
    1) worker="$PWD/scripts/kani/linux_worker.py"
       pin=669e3d52b1c67571bd5ba240ca252eb2c0754c29c2635f32280faf7a7f90cf33
       target=x86_64-unknown-linux-gnu
       prefix=linux-
       image=$(cat "$1/image.txt")
       work=$(mktemp -d "$1/workspace.XXXXXXXX") ;;
    *) echo "Expected zero arguments or a Kani smoke directory" >&2; exit 4 ;;
esac
echo "Evidence directory: $work/store"
for profile in ci quick; do
    id=$(python3 -c 'import secrets; print(secrets.token_hex(16))')
    set -- --manifest-path "$project/${prefix}verilemma.toml" --contracts "$project/${prefix}contracts.lock" \
        --profile "$profile" --worker "$worker" --worker-sha256 "$pin" --target "$target" \
        --store "$work/store" --run-id "$id"
    if [ "$prefix" = linux- ]; then
        set -- "$@" --worker-image "$image"
    fi
    printf '%s\n' "$id" >"$work/$profile.id"
    "$cli" check "$@" >"$work/$profile"
    cat "$work/$profile"
    digest=$(awk '/^run /{print $2}' "$work/$profile")
    "$cli" gate "$@" --run "$digest"
done
grep -q '^2 bounded obligations passed' "$work/ci"
grep -q '^1 bounded obligations passed' "$work/quick"
