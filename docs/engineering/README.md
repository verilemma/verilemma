# Engineering knowledge base

## Start here

1. Run the [local walkthrough](../../README.md). This requires no solver.
2. Read [architecture and trust boundaries](architecture.md) and the [manifest reference](manifest.md).
3. Select an actionable [task](../tasks/README.md) and record outcomes in the [journal](../tasks/journal.md).
4. Follow the [contribution rules](../../AGENTS.md). Use [ADR 001](../adr/001-workspace.md) as a decision record example.

## Roadmap

| Milestone | Exit condition |
| --- | --- |
| Planning CLI | Strict declarations and deterministic profiles on the arithmetic fixture |
| Backend feasibility | Reproduce pass, failure and inconclusive diagnostics with pinned Kani |
| Trusted verification | Match every expected obligation to fresh evidence in an isolated run |
| OCIP test suite | Detect seeded parser and state errors including rejection of all valid input |
| Optional AI assistance | Independently recheck reviewed suggestions without widening authority |
| Public alpha | Clean Linux replay, documented limits and maintainer approval |
| Beta | Compare a reviewed Lean theorem with a bounded claim over their shared domain |

The [original Turkish RFC](../VERILEMMA_DEVELOPMENT_PLAN.md) is historical design context. The English ledger tracks delivery. Proposed commands, version pins and protocol assumptions in the RFC do not describe shipped functionality.

See [evidence and policy](evidence.md) for input fingerprints, stored run integrity, reconciliation and reporting.

## Current handoff

The [standalone counter walkthrough](check.md) exercises check and gate with a native macOS worker. Compare the [Linux workspace run](check.md#linux-workspace-worker) and [local sandbox results](kani.md) with the next CI artifact. The planner supports [contract comparisons](manifest.md#comparing-declared-contracts). Keep raw output, exit status, exact invocation, tool digests and target together. Never substitute synthetic output for observed Kani results.

## Tool diagnostics

On Unix, run `cargo verilemma doctor` in a trusted environment. The probe invokes `cargo kani --version` with a ten-second deadline and 64 KiB combined output budget. It does not load a manifest or install tools. Use `--expect-kani VERSION` for exact comparison. A successful probe establishes only the reported version. Keep toolchain pinning and proof evidence separate.
