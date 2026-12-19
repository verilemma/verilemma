# Kani regression corpus

The .stdout files are verbatim Kani 0.68.0 JSON exports from the macOS arm64 arithmetic experiment. The index records exit status, target, versions, input digests and report digests. Temporary paths and compiler paths in reports are data, never paths to open. Time, temporary names and runtime statistics vary between captures.

Regenerate into a new directory with the pinned native installation described in the [runbook](../../../docs/engineering/kani.md).

```sh
TMPDIR=/private/tmp python3 -B scripts/kani/capture.py --toolchain target/kani-host --output target/exports-new
```

Review index.json and the six .stdout reports before updating expectations. The .stderr streams are local diagnostics and can contain machine-specific information. Do not treat captured regression inputs as fresh verification evidence.

The unreachable cover has exit code zero even though its coverage obligation is unsatisfied. The zero-second harness timeout produces an empty check list. Insufficient unwinding produces a failed unwind check and undetermined assertions. Each must block acceptance for a distinct reason.

The linux-workspace directory contains JSON exports captured on 2026-12-19 by running the Linux worker commands separately through Docker Desktop on Apple Silicon. Both commands used image sha256:d53b5524997b8e4875d50781dd3b070ffe17b19ae589f866194a52b6f8b1c6db, the proofs feature, exact harness selection, default unwind 1 and exited 0. The CLI integration test replays these exports through a stub executable to check evidence binding. Replay is independent of live Docker and CI results.
