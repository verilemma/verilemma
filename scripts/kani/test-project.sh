#!/bin/sh
# Explicit live test for a trusted native macOS arm64 installation.
set -eu
cd "$(dirname "$0")/../.."
export VERILEMMA_KANI_HOME="${VERILEMMA_KANI_HOME:-$PWD/target/kani-host}"
if [ -n "${VERILEMMA_CLI:-}" ]; then
    cli="$VERILEMMA_CLI"
else
    cargo build --locked -p cargo-verilemma
    cli="$PWD/target/debug/cargo-verilemma"
fi
worker="$PWD/scripts/kani/project_worker.py"
pin=91277f2efea792e2e0007488fdd77512118255292985d2ccee350e74843b02ac
work=$(mktemp -d "$PWD/target/counter.XXXXXXXX")
echo "Evidence directory: $work/store"
cp -R examples/bounded-counter "$work/project"
set -- --manifest-path "$work/project/verilemma.toml" --contracts examples/bounded-counter/contracts.lock \
    --store "$work/store" --worker "$worker" --worker-sha256 "$pin" --target aarch64-apple-darwin
run_id=$(python3 -c 'import secrets; print(secrets.token_hex(16))')
"$cli" check "$@" --run-id "$run_id" >"$work/pass"
cat "$work/pass"
digest=$(awk '/^run /{print $2}' "$work/pass")
"$cli" gate "$@" --run-id "$run_id" --run "$digest"

# Introduce a real defect only in the disposable copy.
sed 's/saturating_add/wrapping_add/' examples/bounded-counter/src/lib.rs >"$work/project/src/lib.rs"
expect_exit() {
    expected=$1
    shift
    code=0
    "$@" || code=$?
    if [ "$code" -ne "$expected" ]; then
        echo "Expected exit $expected, observed $code" >&2
        exit 1
    fi
}
expect_exit 4 "$cli" gate "$@" --run-id "$run_id" --run "$digest"
expect_exit 2 "$cli" check "$@" --run-id "$run_id-mutant" >"$work/fail"
cat "$work/fail"
failure=$(awk '/^run /{print $2}' "$work/fail")
expect_exit 2 "$cli" gate "$@" --run-id "$run_id-mutant" --run "$failure"
echo "Validated success, stale evidence rejection and counterexample."
