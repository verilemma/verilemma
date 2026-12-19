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

The executable receives five positional arguments in order. They are the absolute snapshot directory, Cargo package name, exact harness entry, decimal unwind bound and target triple. Run the named harness once and write only its Kani 0.68.0 JSON export to stdout. Write diagnostics to stderr. Return the actual Kani exit status. The Unix coordinator imposes a 180-second per-process deadline and a 16 MiB combined output budget. Version 1 rejects explicit workspace and backend settings because it cannot enforce these overrides.

The worker must enforce the compiler and solver inventory, invocation, build settings and isolation. A file digest identifies only the executable. Protect its dependencies, environment and configuration separately. Snapshot comparisons detect persistent edits. They do not confine processes. Use this local interface only with trusted projects and workers. Production merge authorization requires independent protected collection.
