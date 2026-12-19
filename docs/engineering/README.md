# Engineering knowledge base

## Start here

1. Run the [local walkthrough](../../README.md). This requires no solver.
2. Read [architecture and trust boundaries](architecture.md) and the [manifest reference](manifest.md).
3. Select an actionable [task](../tasks/README.md) and record outcomes in the [journal](../tasks/journal.md).
4. Follow the [contribution rules](../../AGENTS.md). Use [ADR 001](../adr/001-workspace.md) as a decision record example.

## Milestones and delivery

The [README milestones](../../README.md#milestones) describe planned work and completion criteria. The [task ledger](../tasks/README.md) tracks each deliverable. The [journal](../tasks/journal.md) records observed test results and limitations.

See [evidence and policy](evidence.md) for input fingerprints, stored run integrity, reconciliation and reporting.

## Current handoff

The [standalone counter walkthrough](check.md) exercises check and gate with a native macOS worker. Compare the [Linux workspace run](check.md#linux-workspace-worker) and [local sandbox results](kani.md) with the [hosted Linux results](ci.md). The planner supports [contract comparisons](manifest.md#comparing-declared-contracts). Keep raw output, exit status, exact invocation, tool digests and target together. Never substitute synthetic output for observed Kani results.

## Tool diagnostics

On Unix, run `cargo verilemma doctor` in a trusted environment. The probe invokes `cargo kani --version` with a ten-second deadline and 64 KiB combined output budget. It does not load a manifest or install tools. Use `--expect-kani VERSION` for exact comparison. A successful probe establishes only the reported version. Keep toolchain pinning and proof evidence separate.

See [release readiness](release.md) for inventory coverage and outstanding decisions.

See [optional backend experiments](../../tests/research/README.md) for the isolated extraction fixture.
