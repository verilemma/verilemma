# Architecture and trust boundaries

## Current code

```text
crates/cargo-verilemma    arguments, file reads, rendering, process exit
    ├── verilemma-config  strict TOML decoding and conversion
    │   └── verilemma-core
    └── verilemma-core    declarations, registry invariants, profile selection
examples/minimal-arithmetic  independent verification target
scripts/                  repeatable developer checks
docs/adr/                 architectural decisions
docs/tasks/               work status and observed outcomes
```

The CLI reads one file. The decoder rejects unsupported fields. The registry validates every profile before exposing any plan. Stable IDs determine order. A property stores a declared target and harness path. Neither path has been resolved against source at this stage.

## Planned execution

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
