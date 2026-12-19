# Architecture and trust boundaries

## Current code

```text
crates/cargo-verilemma    arguments, worker protocol, rendering and process exit
crates/verilemma/src      library API and replay
    core/                 declarations, registry invariants and profile selection
    config/               strict TOML decoding and contract conversion
    backend/              adapter and executor contracts
    evidence/             source identities and content-addressed records
    policy/               obligation matching and review
    kani/                 pinned Kani export interpretation
    executor/             bounded Unix process handling (execution feature)
    workspace/            Cargo metadata resolution (execution feature)
crates/verilemma-assist   private scratch proposals outside the verification path
examples/minimal-arithmetic  independent verification target
scripts/                  repeatable developer checks
docs/adr/                 architectural decisions
docs/tasks/               work status and observed outcomes
```

The [two-package design](../adr/004-public-packages.md) keeps execution opt-in for library consumers. The CLI reads a manifest and optionally compares it with a contract lock and harness files. The decoder rejects unsupported fields. The registry validates every profile before exposing any plan. Stable IDs determine order. A property stores a declared target and harness path. Neither path has been resolved against source at this stage.

## Single-obligation assessment

The backend module separates invocation planning, process execution and output decoding. The assessment retains the raw execution, any decoded finding and a decision. Interrupted runs skip decoding even if a partial output looks successful. Normal nonzero exits can carry counterexamples. A zero exit with a matching positive report makes an obligation eligible for further review. Eligibility cannot authorize a merge.

The backend interfaces have mock-based tests. The [Kani adapter](../../crates/verilemma/src/kani/) also checks captured exports against expected assertion sites, reachability and unwind checks. The CLI uses this adapter in [check and gate](check.md). The separate `kani-smoke` command runs the fixed arithmetic experiment.

## Protected execution goals

A coordinator loads independently approved contracts and policy. A contract identifies the target, assertion, domain, allowed assumptions, required covers and assurance. The coordinator resolves a source snapshot and supplies an immutable invocation to an isolated worker. A trusted collector records process status separately from backend outcomes. The policy engine compares fresh evidence with the expected obligations. Only this last step can authorize a passing verification decision.

| Risk | Required control | Negative test |
| --- | --- | --- |
| Alternate verification code | Review target, feature, cfg and stub differences | Replace the target under cfg(kani) |
| Vacuous success | Protected assertions, positive reachability and mutations | Reject every valid input |
| Untrusted build scripts | No secrets or network, limited resources, read-only inputs | Attempt an input write |
| Forged results | Protected collector and run-bound digests | Replay an old success after an edit |
| Missing checks | Reconcile complete expected set | Drop or duplicate a harness |
| Agent edits | Scratch-only suggestions and independent clean rerun | Change an approved bound |

These controls are planned. The workspace CI job runs ordinary development checks only. Use trusted local source until worker isolation exists.

## Local execution

The Unix executor starts trusted programs directly with argument vectors and closed stdin. Both pipes share one output budget. It polls nonblocking pipes until EOF and reaps the leader. A deadline, cancellation or excess output triggers group termination. A failed cleanup blocks assessment. The deadline is checked after spawning and during collection. This runner inherits the environment and provides no filesystem or network isolation. It is unsuitable for untrusted submissions.

## Cargo workspace discovery

The workspace crate consumes version 1 Cargo metadata through the bounded executor. It resolves crate roots for selected properties and validates explicitly requested features against workspace members. Normal planning remains independent of Cargo execution.
