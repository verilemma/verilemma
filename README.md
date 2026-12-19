# Verilemma

Verilemma is a Rust library and Cargo CLI for planning verification and reviewing evidence. The current build creates starter manifests, validates declarations, lists claims and resolves profiles. It can probe Kani’s version and run the fixed arithmetic experiment. Use [check and gate](docs/engineering/check.md) with a trusted project and a separately pinned worker. Protected merge automation remains unavailable.

## Embed the Rust library

Use a local path dependency while the library is in development. Adjust the relative path to your checkout.

```toml
[dependencies]
verilemma = { path = "../verilemma/crates/verilemma" }
```

```rust
let registry = verilemma::parse(include_str!("../verilemma.toml")).unwrap();
for property in registry.plan("ci").unwrap() {
    println!("{} -> {}", property.id, property.entry);
}
```

See the [tested queue example](crates/verilemma/src/lib.rs). The library works without a Cargo subprocess or a Kani installation for planning. OCIP is confined to the test suite. The current manifest supports Kani declarations and the built-in smoke command covers only the arithmetic example.

## Run the first example

Use rustup and Python 3.9 or newer. Run from the repository root in a POSIX shell. The workspace pins the Rust toolchain.

```sh
sh scripts/check.sh
cargo build --locked -p cargo-verilemma
export PATH="$PWD/target/debug:$PATH"
cargo verilemma list --properties --manifest-path examples/minimal-arithmetic/verilemma.toml
cargo verilemma plan --profile ci --manifest-path examples/minimal-arithmetic/verilemma.toml
```

Expect ADD-01 and ADD-02 in that order. Select the smoke profile for ADD-01 alone. Configuration errors exit with code 4. A successful plan only means the declarations were resolved.

## Inspect local tooling

From a trusted Unix workspace, check whether Cargo can find Kani and resolve a plan against real Cargo metadata.

```sh
cargo verilemma doctor
cargo verilemma plan --manifest-path examples/minimal-arithmetic/verilemma.toml \
  --contracts examples/minimal-arithmetic/contracts.lock --cargo-manifest-path Cargo.toml
```

Use `doctor --expect-kani VERSION` to require an exact semantic version. The probe exits with code 4 if it cannot confirm the requested version. The planning example works even if Kani is absent.

## Start a new plan

After building the CLI and adding it to your PATH, run these commands from a Rust project directory.

```sh
cargo verilemma init
cargo verilemma list
cargo verilemma plan
```

The first command creates `verilemma.toml` and refuses to overwrite an existing file. Use `--manifest-path` to choose a different destination. Replace the sample claim, package, function, harness and unwind limit with your own values. The planner does not check whether the named Rust functions exist.

## Repository layout

| Directory | Responsibility |
| --- | --- |
| [cargo-verilemma](crates/cargo-verilemma/) | Cargo subcommand, starter template and CLI tests |
| [verilemma-config](crates/verilemma-config/) | Strict TOML decoding |
| [verilemma-core](crates/verilemma-core/) | Property registry and deterministic planning |
| [verilemma-backend](crates/verilemma-backend/) | Adapter and executor interfaces with mock-based assessment tests |
| [verilemma-executor](crates/verilemma-executor/) | Unix process groups, cancellation and bounded output |
| [verilemma-workspace](crates/verilemma-workspace/) | Cargo workspace member, feature and target discovery |
| [verilemma-evidence](crates/verilemma-evidence/) | Source fingerprints, input identities and content-addressed run storage |
| [verilemma-policy](crates/verilemma-policy/) | Expected property and harness reconciliation |
| [minimal-arithmetic](examples/minimal-arithmetic/) | Planning example and two Kani arithmetic harnesses |
| [OCIP test fixtures](tests/fixtures/ocip/) | Test-only protocol reference cases, outside production crates |
| [docs](docs/engineering/) | Architecture, task history and manifest reference |
| [scripts](scripts/) | Workspace checks and task validation |

## Engineering

Start with the [knowledge base](docs/engineering/README.md), [task ledger](docs/tasks/README.md) and [development journal](docs/tasks/journal.md).

## Fingerprint a local checkout

```sh
cargo verilemma fingerprint --root . --manifest-path examples/minimal-arithmetic/verilemma.toml --profile ci
```

The digest covers the selected tree, including untracked files and lockfiles, the exact manifest and the profile name. See [evidence and policy](docs/engineering/evidence.md) for exclusions and trust limits.

## Inspect an example report

See [SARIF diagnostics](docs/engineering/evidence.md#sarif-diagnostics) for editor and CI integration.

This creates an explicitly synthetic counterexample for the report reader. No verifier is involved.

```sh
RUN=$(cargo run --quiet --locked -p verilemma-evidence --example report_fixture)
cargo verilemma report --store target/report-demo --run "$RUN"
cargo verilemma report --store target/report-demo --run "$RUN" --format json
```

A successful report command means the referenced files passed integrity checks and could be rendered. The recorded outcome can still be a failure.

## Verify multiple workspace members

The [workspace example](docs/engineering/check.md#workspace-protocol-v2) selects feature-gated harnesses from two packages. Run it with the native macOS worker or the [Linux Docker worker](docs/engineering/check.md#linux-workspace-worker). Only trusted development projects are supported.

## Verify a standalone package

The [bounded counter walkthrough](docs/engineering/check.md#live-standalone-counter-example) runs check and gate on macOS arm64 with a pinned native worker. It also demonstrates how changing the implementation invalidates stored evidence and produces a counterexample. Use only trusted source code.

## Kani experiment

The [native reproduction](docs/engineering/kani.md#native-macos-arm64-reproduction) runs real Kani 0.68.0 and CBMC 6.11.0 on macOS arm64 for the trusted arithmetic fixture. Two bounded checks passed and an intentional overflow assertion failed. The [Rust decoder](crates/verilemma-kani/) also checks six captured reports, including a timeout and an impossible cover.

## Kani sandbox experiment

The [Linux smoke workflow](.github/workflows/kani-smoke.yml) exercises a Docker worker, two arithmetic harnesses and an intentionally false assertion. See the [runbook](docs/engineering/kani.md) for local execution and artifact review. From the trusted source checkout used to build the CLI, select a fresh output directory for each run.

```sh
cargo verilemma kani-smoke --output target/kani-docker-first
# Only on macOS arm64 with the pinned native tools installed, without isolation
cargo verilemma kani-smoke --native-toolchain target/kani-host --output target/kani-native-first
```

The Docker image build needs network access. The command always runs the same fixture regardless of manifest settings. A successful experiment does not authorize merges.
