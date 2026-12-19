# Kani regression corpus

The .stdout files are verbatim Kani 0.68.0 JSON exports from the macOS arm64 arithmetic experiment. The index records exit status, target, versions, input digests and report digests. Temporary paths and compiler paths in reports are data, never paths to open. Time, temporary names and runtime statistics vary between captures.

Regenerate into a new directory with the pinned native installation described in the [runbook](../../../docs/engineering/kani.md).

```sh
TMPDIR=/private/tmp python3 -B scripts/kani/capture.py --toolchain target/kani-host --output target/exports-new
```

Review index.json and the six .stdout reports before updating expectations. The .stderr streams are local diagnostics and can contain machine-specific information. Do not treat captured regression inputs as fresh verification evidence.

The unreachable cover has exit code zero even though its coverage obligation is unsatisfied. The zero-second harness timeout produces an empty check list. Insufficient unwinding produces a failed unwind check and undetermined assertions. Each must block acceptance for a distinct reason.
