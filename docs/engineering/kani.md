# Kani feasibility and sandbox checks

The Linux worker is an experimental test runner for the trusted arithmetic fixture. The development CLI exposes it through kani-smoke. It mounts only the source directory read-only and writes temporary files inside the container. The host collects output. The probe checks user identity, mount flags, an attempted input write, scratch writes, interfaces and route availability. See [Docker network isolation](https://docs.docker.com/engine/network/drivers/none/).

A unit test of Docker arguments is not evidence of isolation. Record a successful probe on the actual worker before relying on its restrictions. Docker Desktop and GitHub Actions are separate environments. Do not run untrusted code or supply credentials to this experiment.

The worker requests two CPUs, 4 GiB of memory without extra swap, 256 processes and a 1 GiB scratch filesystem. The probe checks cgroup v2 CPU, memory, swap and PID limits and measures scratch capacity with statvfs. The host treats Docker's OOMKilled flag as resource failure, separately from a subprocess timeout. Exit 137 on its own does not establish an out-of-memory kill.

## Pinned toolchain

[toolchains.json](../../scripts/kani/toolchains.json) records the release archives and installed binaries for Linux x86-64 and macOS arm64. The installer compares every archive with SHA-256 before extraction. The expected digests come from the [Kani 0.68.0 release](https://github.com/model-checking/kani/releases/tag/kani-0.68.0) and [Rust nightly manifest](https://static.rust-lang.org/dist/2026-08-21/channel-rust-nightly.toml). Rust 1.100.0-nightly (8925ea358) and CBMC 6.11.0 are required. The local installation does not change the default Rust toolchain.

The container build sends only the Dockerfile, installer and lock, and uses a Debian base tag. Runtime containers use the resulting image ID. Both archive sets were checked locally. The Debian tag and system packages can change between builds.

## Local Linux validation on 2026-12-19

Docker Desktop on Apple Silicon ran linux/amd64 image `sha256:d53b5524997b8e4875d50781dd3b070ffe17b19ae589f866194a52b6f8b1c6db`. All four installed binary digests matched the Linux lock. The worker passed the identity, capability, mount, network and resource probes. Both positive cases returned 0 with the required covers satisfied. The negative control returned 1 with the expected assertion failure. The Rust validator and textual checks agreed on all three cases.

The local Python process could not open the Docker socket. The stages ran individually with `docker run --rm` using the worker options. The Python create/start/inspect lifecycle and the GitHub Actions artifact still need an end-to-end check on a runner with Docker access.

## Running the experiment

The **Kani sandbox smoke** GitHub Actions workflow runs on pushes to dev and main, or by manual dispatch. On Linux x86-64 with Docker and cgroup v2, run the same experiment with a fresh output directory.

```sh
cargo run --locked -p cargo-verilemma -- kani-smoke --output "target/kani-$(date +%s)"
```

Run from the trusted checkout that built the CLI. The Unix launcher uses a 40-minute timeout and a 16 MiB combined output budget. It requires both a successful runner exit and the three expected summary entries. An existing destination, missing tool, runner failure or invalid summary returns 4. Docker failure never triggers a native fallback. Use --native-toolchain only for a trusted local macOS installation. The summary records smoke outcomes and carries no policy authority.

The image build requires network access. Each runtime invocation starts a separate network-disabled container. The worker copies lib.rs and verification.rs from the read-only arithmetic fixture to scratch and generates a dependency-free Cargo manifest. This tests the fixture in isolation, not a build of the entire repository.

| Harness | Required observation |
| --- | --- |
| exact_sum | Named harness, successful verification, exit 0 |
| overflow | Named harness, successful verification, exit 0 |
| negative_control | Named failing assertion VL_EXPECTED_OVERFLOW_FAILURE, failed verification, exit 1 |

The negative control appends a deliberately false assertion in scratch only. A compiler error, missing summary, timeout, unexpected success or unrelated failure fails the experiment. Both runners use the host Rust validator as well as the textual summary. The validator requires the named assertion and cover sites, tool versions, target and matching exit code. Failed unwinding, timeout and unsatisfiable covers have distinct non-success outcomes. Kani can return exit 0 for a missing cover. The pinned invocation supplies the unwind limit because the JSON alone does not attest the command line.

Inspect the workflow log and the kani-smoke artifact. It contains the available invocation arguments, raw output streams, worker states, tool inventory and summary. Capture may stop before the summary if preparation fails. Do not treat fixture logs generated by unit tests as real backend evidence. Review CI evidence separately from local Docker Desktop results.

## Native macOS arm64 reproduction

For trusted arithmetic source only, the following runs the pinned release without Docker. It does not exercise isolation. Choose a fresh destination for installation and a new directory for every capture.

```sh
python3 -B scripts/kani/provision.py aarch64-apple-darwin target/kani-host
python3 -B scripts/kani/native.py --toolchain target/kani-host --output target/native-first
```

The helper validates the tool inventory before running only the known fixture. Kani receives `--exact --harness verification::NAME --default-unwind 1 -Z unstable-options --export-json result.json`. The worker returns the JSON file unchanged on stdout and captures the human-readable output on stderr. The arithmetic fixture passed both checks on macOS arm64 with Kani 0.68.0 and CBMC 6.11.0. The negative control produced the expected counterexample. This is not an isolated Linux result.

## Parsing frozen observations

The [Rust decoder](../../crates/verilemma-kani/) accepts schema 1.0 single-harness exports from Kani 0.68.0. It checks tool identities, summary counts, harness references and the supported check categories before any interpretation. Failure and timeout observations can decode successfully. See the [six live captures](../../tests/fixtures/kani/) for regression inputs. Unsupported formats fail closed.

## Configuration review

The [fixture policy](../../scripts/kani/fixture.py) pins both Cargo manifests and both source files for this dependency-free example. The scratch manifest resolves the inherited package version, edition, publish setting and lints. Its standalone workspace excludes other members. The only reviewed Kani conditional loads the verification module. Any source edit requires re-review, including changes under cfg(kani). The worker checks the bytes it will write before appending any test control. Local Cargo configuration files and an implicit build script are rejected.

These pins assume trusted runner code. They cover this fixture only and do not compare arbitrary Cargo dependency graphs, external Cargo configuration or compiler flags. Never refresh the hashes automatically.

## Project-specific export binding

The Rust function `verilemma_kani::collect` consumes one execution, a planned property, its reviewed contract and a target triple. Each executable contract needs a `kani` table with positive assertion_line and cover_line values and the exact assertion_description emitted by Kani. See the [example lock](../../examples/minimal-arithmetic/contracts.lock). The harness path and cover description come from the existing contract. Review these values independently of the candidate run. Earlier locks remain valid for planning.

This adapter supports one required cover per property. It fingerprints both raw streams, ignores partial success output after interruption and requires the coordinator to enforce the actual invocation. An export cannot attest the build configuration or unwind flag.
