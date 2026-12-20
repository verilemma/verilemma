<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/verilemma-logo-dark.svg">
    <img src="assets/brand/verilemma-logo.svg" alt="Verilemma" width="430">
  </picture>
</h1>

Verilemma is a Rust library and Cargo subcommand for **planning bounded verification, running Kani, and reviewing the evidence**. Give each property a stable ID, choose the properties a profile requires, and check that the recorded results cover the same source, harnesses, and bounds.

**[Public alpha 0.1.0-alpha.1](https://github.com/verilemma/verilemma/releases/tag/v0.1.0-alpha.1)** · [Quick start](#quick-start) · [Rust API](#rust-api) · [Examples](#examples) · [Milestones](#milestones) · [Contributing](#contributing)

Consider a byte counter that should never decrease. A saturating increment satisfies that property. A wrapping increment takes 255 back to 0. In the [counter walkthrough](docs/engineering/check.md#live-standalone-counter-example), changing that one operation invalidates the previous run. A fresh Kani run then finds a counterexample.

> Use trusted projects and workers. A successful check applies to the declared domain and bounds. Protected CI and automatic merge approval are still under development.

## Quick start

Install the [Cargo subcommand](https://crates.io/crates/cargo-verilemma/0.1.0-alpha.1) on Unix with Rust and Cargo.

```sh
cargo install cargo-verilemma --version '=0.1.0-alpha.1' --locked
```

To try the arithmetic example, clone this repository and run the following command from its root. Planning needs no solver.

```sh
cargo verilemma plan --profile ci --manifest-path examples/minimal-arithmetic/verilemma.toml
```

```text
Profile ci (plan only, no verification performed)
ADD-01  minimal-arithmetic  minimal_arithmetic::add -> verification::exact_sum  kani unwind=1
ADD-02  minimal-arithmetic  minimal_arithmetic::add -> verification::overflow  kani unwind=1
```

Try `--profile smoke` to select just `ADD-01`. The [manifest](examples/minimal-arithmetic/verilemma.toml) lists the required IDs in reverse order so you can see the planner sort them.

To compare the declarations with a reviewed lock and resolve the package against Cargo metadata, run

```sh
cargo verilemma plan --manifest-path examples/minimal-arithmetic/verilemma.toml \
  --contracts examples/minimal-arithmetic/contracts.lock --cargo-manifest-path Cargo.toml
```

In your own project, `cargo verilemma init` creates a starter manifest without overwriting an existing file. Edit the package, item, claim, harness, and bounds, then run `cargo verilemma list` and `cargo verilemma plan`. See the [manifest reference](docs/engineering/manifest.md) for the supported fields.

### Build from source

Use rustup and a POSIX shell. Active development happens on `dev`. The [workspace toolchain](rust-toolchain.toml) pins Rust 1.95.0. Planning needs no solver. Run from the repository root.

```sh
cargo build --locked -p cargo-verilemma
export PATH="$PWD/target/debug:$PATH"
cargo verilemma plan --profile ci --manifest-path examples/minimal-arithmetic/verilemma.toml
```

## Rust API

Add the [library](https://crates.io/crates/verilemma/0.1.0-alpha.1) to your project’s `Cargo.toml`. Planning works with the default features. The CLI enables the optional `execution` feature for Cargo workspace discovery and local process execution.

```toml
[dependencies]
verilemma = "=0.1.0-alpha.1"
```

With `verilemma.toml` at the root of your package, this `src/main.rs` prints the selected harnesses without starting Cargo or Kani.

```rust
fn main() -> Result<(), String> {
    let manifest = include_str!("../verilemma.toml");
    let registry = verilemma::parse(manifest).map_err(|err| err.to_string())?;
    for property in registry.plan("ci")? {
        println!("{} -> {}", property.id, property.entry);
    }
    Ok(())
}
```

The [library entry point](crates/verilemma/src/lib.rs) also exposes contracts, backend interfaces, evidence storage, and policy review. [Replay](docs/engineering/evidence.md#replaying-a-reviewed-run-in-rust) accepts a caller-supplied collector and compares fresh observations with a reviewed baseline.

## From a plan to a decision

| Command | What it does |
| --- | --- |
| `doctor` | Checks the local Kani version. Use `--expect-kani 0.68.0` for an exact match. |
| `fingerprint` | Hashes source files, including untracked inputs, together with the manifest and profile. |
| `check` | Runs each selected harness through a pinned worker and stores raw output and normalized records. |
| `gate` | Rechecks a trusted run digest against current inputs, raw exports, required covers, and bounds without rerunning Kani. |
| `report` | Renders recorded observations as text, JSON, or SARIF 2.1.0 without evaluating policy. |

The [check and gate guide](docs/engineering/check.md) explains worker arguments, exit codes, and resource limits. Supply the approved contract lock, worker digest, fresh run ID, and expected evidence digest through trusted channels. A stored digest alone cannot authenticate the worker.

## Examples

| Example | What to try |
| --- | --- |
| [Minimal arithmetic](examples/minimal-arithmetic/) | Compare exact addition with overflow handling, then run a deliberately false assertion as a negative control. |
| [Bounded counter](examples/bounded-counter/) | Run `sh scripts/kani/test-project.sh` on macOS arm64 to see stale evidence rejection and a real counterexample. |
| [Feature workspace](examples/feature-workspace/) | Select two packages with `ci` or one with `quick`. Follow the [native](docs/engineering/check.md#workspace-protocol-v2) or [Linux Docker](docs/engineering/check.md#linux-workspace-worker) walkthrough. |

The [Kani runbook](docs/engineering/kani.md) covers provisioning and tool hashes. The native macOS arm64 worker runs without isolation. The Linux x86-64 worker uses Docker with read-only inputs, disabled networking, and resource limits. The image build requires network access. See the [hosted Linux results](docs/engineering/ci.md) for a completed run.

To try the arithmetic smoke test, choose one command and a fresh output directory.

```sh
# Linux Docker worker
cargo verilemma kani-smoke --output target/kani-docker-first

# macOS arm64 after provisioning the native tools
cargo verilemma kani-smoke --native-toolchain target/kani-host --output target/kani-native-first
```

### Reproduce a source installation

From a fresh trusted checkout on Apple Silicon with rustup installed, run

```sh
python3 -B scripts/kani/provision.py aarch64-apple-darwin target/kani-host
sh scripts/test-install.sh
```

This installs a locked debug build under a new directory in target, plans all three examples and uses the installed CLI for arithmetic, counter and workspace checks. The smoke command depends on the original checkout. Native execution has no sandbox.

## Inspect an example report

This walkthrough creates a synthetic counterexample so you can explore the report formats without running a verifier.

```sh
RUN=$(cargo run --quiet --locked -p verilemma --example report_fixture)
cargo verilemma report --store target/report-demo --run "$RUN"
cargo verilemma report --store target/report-demo --run "$RUN" --format json
cargo verilemma report --store target/report-demo --run "$RUN" --format sarif
```

A successful report command means the stored objects passed integrity checks and could be rendered. The reported property can still have failed. See [evidence and policy](docs/engineering/evidence.md) for storage guarantees, fingerprint exclusions, and source location checks.

## Milestones

The current preview includes the Rust API, Cargo CLI, Kani 0.68.0 integration, workspace profiles, evidence replay, and reporting. Kani remains the only supported verification backend. See the [task ledger](docs/tasks/README.md) for individual results and the [release review](docs/engineering/release.md) for outstanding decisions.

| Milestone | Current scope and remaining work |
| --- | --- |
| **Protected CI** | [Linux rechecks and measurements](docs/engineering/ci.md) are recorded. A separate collector identifies PR diagnostics. Default-branch rollout and enforced review remain open. |
| **Verification test suite** | The [OCIP fixtures](tests/fixtures/ocip/) cover framing, session transitions, split inputs and release rules. The suite detected 13 seeded defects and completed a ten-minute differential fuzz run. These fixtures ship no protocol implementation. |
| **Public alpha** | [Clean source installation](docs/engineering/ci.md#clean-source-installation) and three examples passed on Apple Silicon. Both crates are on crates.io. [Verify the signed release](docs/engineering/release.md#signed-github-prerelease). [Registry checks](docs/engineering/release.md#registry-verification) passed. Use the [private reporting channel](SECURITY.md#reporting) for security issues. |
| **Optional proof assistance** | [Five local search tasks](docs/adr/003-assistance.md) passed independent reruns. This experiment accepts five expressions and has no authority over verification policy. |
| **Hax and Lean beta** | [Research fixtures](tests/research/) separate extraction from theorem checking. Lean and Kani agree on byte addition. Proving the generated Lean translation remains open. |

The research directory also contains Verus diagnostics, Charon inventory checks and synthetic Why3 tests. Remote workers, reusable policies and change impact analysis remain future work.

## Contributing

See [tested platforms and security reporting](SECURITY.md). This preview is available for feedback. Verilemma is licensed under the [MIT License](LICENSE).

Feedback on the manifest, Rust API, and verification diagnostics is welcome. For a reproducible issue, include the target triple, tool versions, command, and a minimal example with sensitive data removed.

Run the local checks with Python 3.9 or newer, OpenSSH with SSH signature support and the pinned Rust toolchain.

```sh
sh scripts/check.sh
```

The suite checks formatting, Clippy, Rust and Python tests, task records, and test-only protocol fixtures. Live Kani runs are separate. See the [engineering guide](docs/engineering/README.md), [crate layout](docs/engineering/architecture.md), [task ledger](docs/tasks/README.md), [development journal](docs/tasks/journal.md), and [changelog](CHANGELOG.md).
