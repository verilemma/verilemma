# Checking a trusted project

Run from a trusted directory. Supply an independently approved contract lock with [Kani sites](kani.md#project-specific-export-binding), worker binary, worker SHA-256, target triple and fresh coordinator-issued run ID. The manifest directory is the source root. Keep the store and worker outside it. Keep all inputs stable during both commands.

```sh
set -- --manifest-path "$PROJECT/verilemma.toml" --contracts "$REVIEWED_LOCK" \
  --profile ci --worker "$WORKER" --worker-sha256 "$APPROVED_DIGEST" \
  --target "$TARGET" --run-id "$RUN_ID" --store "$STORE"
cargo verilemma check "$@"
# Obtain RUN_DIGEST from the trusted check process through a protected channel.
cargo verilemma gate "$@" --run "$RUN_DIGEST"
```

Check copies the input tree, verifies the reviewed harness files and runs each selected harness separately. It retains raw stdout and stderr and prints the run digest when a complete record set is available. A digest can also identify a failed run. Gate loads the expected digest without invoking the worker. It reinterprets each raw export, checks all normalized fields, verifies current inputs and evaluates the complete policy. A new run needs a new unpredictable ID. Never source that ID or digest from the candidate project.

| Exit | Meaning |
| --- | --- |
| 0 | All selected bounded obligations passed |
| 2 | Counterexample or policy block |
| 3 | Inconclusive, interrupted, unsupported configuration or resource limit |
| 4 | Invalid arguments, configuration, tool identity, input or evidence |
| 5 | Internal worker stream or cleanup failure |

## Worker protocol v1

The executable receives five positional arguments in order. They are the absolute snapshot directory, Cargo package name, exact harness entry, decimal unwind bound and target triple. Run the named harness once and write only its Kani 0.68.0 JSON export to stdout. Write diagnostics to stderr. Return the actual Kani exit status. The Unix coordinator imposes a 180-second per-process deadline and a 16 MiB combined output budget. An explicit workspace table selects protocol v2. Resource settings require the Linux image worker.

The worker must enforce the compiler and solver inventory, invocation, build settings and isolation. A file digest identifies only the executable. Protect its dependencies, environment and configuration separately. Snapshot comparisons detect persistent edits. They do not confine processes. Use this local interface only with trusted projects and workers. Production merge authorization requires independent protected collection.

## Live standalone counter example

On macOS arm64, provision the [native tools](kani.md#native-macos-arm64-reproduction) under target/kani-host. From the repository root run the following command.

```sh
sh scripts/kani/test-project.sh
```

The [standalone package](../../examples/bounded-counter/) checks that advancing a byte counter never decreases it. Its cover requires the maximum input to be reachable. The script verifies the original package, changes saturating addition to wrapping addition in a temporary copy, rejects the stale digest and requires a new counterexample from both commands. Evidence stays under the printed target directory.

The [reference worker](../../scripts/kani/project_worker.py) checks selected executable hashes and the tool inventory lock before running Cargo offline with a private build directory. It requires a trusted macOS arm64 installation, a standalone package with Cargo.lock and offline dependencies, and a trusted environment. It uses no sandbox. Cargo and Kani can execute project-controlled code. Never use this worker on untrusted submissions or for protected merge approval.

## Workspace protocol v2

A reviewed workspace table selects protocol v2. The coordinator checks that the requested worker target matches the workspace target and selects one package per required property. It prepends two arguments to the v1 invocation. The first is `--workspace-v2`. The second is a comma-separated feature list, an empty argument for Cargo defaults, or a literal `*` for all features. The worker passes named features as a single argument to Kani. The version and target are bound to the tool role in evidence. Both versions support the Linux limits described below.

The [two-member example](../../examples/feature-workspace/) keeps its harnesses behind the proofs feature. Reviewed source locations are relative to the workspace root. Run `sh scripts/kani/test-workspace.sh` with the provisioned macOS tools. The ci profile requires both packages and quick selects only demo-limits. Each invocation uses its own scratch build directory. The package name and feature list are enforced by the worker and Cargo. Use the plan command with Cargo metadata for preflight checks.

## Linux workspace worker

The [Linux launcher](../../scripts/kani/linux_worker.py) accepts `--image sha256:…` before either protocol. Supply the independently trusted local image ID to both CLI commands using `--worker-image`. The coordinator includes it in the tool role and rejects non-Linux targets. The launcher checks the hashes of its two Python helpers, stages a separate readable copy under a private parent and mounts only that copy read-only. It uses network-none, a read-only root, UID and GID 10001, dropped capabilities and the [smoke limits](kani.md). By default the container has its own 145-second deadline and a five-second termination grace period. A forced kill cannot establish an OOM diagnosis.

For a development run with Docker access, use a new output directory and the image just built and probed by the smoke command.

```sh
out="target/kani-$(date +%s)"
cargo run --locked -p cargo-verilemma -- kani-smoke --output "$out"
sh scripts/kani/test-workspace.sh "$out"
```

The workflow runs ci and quick, saving their run IDs, digest lines and content-addressed store under the smoke artifact. Check the artifact independently before relying on the results. This is a trusted development workflow. It has no protected approval authority.

On 2026-12-19 both feature-gated workspace harnesses passed in separate linux/amd64 Docker runs. The limits harness passed with all features and failed to match with proofs disabled. The local Python process lacked socket access, so the CLI regression used the captured exports. The [hosted Linux workflow](ci.md) subsequently ran both profiles end to end.


## Linux resource limits

The optional [Kani settings](manifest.md#optional-workspace-and-resource-settings) apply to each selected harness. When present, the CLI sends `--limits SECONDS MIB` immediately after the image arguments. The worker applies the solver deadline, grants five seconds for forced termination and sets equal Docker memory and memory-swap values. It verifies the actual cgroup v2 memory ceiling and zero swap before running Kani. The host deadline includes an additional 35 seconds for startup and cleanup.

The worker accepts 6 through 4096 MiB per container, preserving the existing sandbox ceiling. Small allocations may prevent startup. A request beyond this range or explicit limits without the Linux image returns 3. A timeout or forced kill is inconclusive.

The coordinator runs at most jobs harnesses in a batch, capped by available host parallelism. It waits for the batch and writes evidence in plan order. Budget for up to jobs times max_memory_mib across containers plus host overhead. Without explicit settings it runs one harness at a time with the original 4 GiB container limit. The [Linux example](../../examples/feature-workspace/linux-verilemma.toml) uses two jobs, 2048 MiB each and a 90-second deadline.
