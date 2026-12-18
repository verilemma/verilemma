# Development ledger

Each row is one deliverable. IDs retain the parent number from RFC §11. Work within each milestone in dependency order. Independent work may move ahead. **Done** requires a dated entry in [the journal](journal.md) with implementation notes, a test command, observed results and remaining limitations. **Blocked** requires a reason in the journal. Other states are **Open** and **Active**.

## Foundation and first backend

| ID | State | Deliverable and acceptance test |
| --- | --- | --- |
| VL-001a | Done | Establish English knowledge base and validate task records locally. |
| VL-001b | Done | Document crate boundaries and identify untrusted inputs before execution. |
| VL-001c | Open | Record maintainer approval and ownership rules for policy and tool changes. |
| VL-004a | Done | Build the locked Rust workspace and pass formatting and strict lint checks. |
| VL-004b | Open | Run the repository checks on Linux CI and retain the job result. |
| VL-004c | Active | Set up task commits and verify that main and dev preserve the bootstrap history locally. |
| VL-004d | Active | Publish main and dev and confirm both upstream branch tips. |
| VL-002a | Done | Compare byte addition against a widened reference for every input pair. |
| VL-002b | Blocked | Pin Kani, compiler and CBMC on Linux and record versions and digests. |
| VL-002c | Open | Run both arithmetic harnesses and a deliberate failing variant with the pinned backend. |
| VL-002d | Open | Freeze raw pass, failure, timeout, insufficient unwind and unreachable cover outputs. |
| VL-005a | Open | Parse the planning subset and reject unknown keys and unsupported versions. |
| VL-005b | Open | Reject duplicate or missing requirements and resolve deterministic profile plans. |
| VL-005c | Open | Bind each contract to an approved assertion, input domain and required covers. Reject a changed assertion. |
| VL-005d | Open | Validate workspace, target, feature and resource settings against a versioned schema. |
| VL-009a | Open | Exercise list and plan through direct and Cargo-style invocations. |
| VL-009b | Open | Add doctor with explicit diagnostics for a missing or mismatched backend. |
| VL-009c | Open | Add init and verify it preserves existing manifests. |

## Execution and policy

| ID | State | Deliverable and acceptance test |
| --- | --- | --- |
| VL-006a | Open | Resolve package and target via Cargo metadata. Reject ambiguous targets. |
| VL-006b | Open | Compare production and verification configuration. Reject unapproved conditional substitutions. |
| VL-007a | Open | Separate process status, verification outcome and policy decision. Test a mock backend. |
| VL-007b | Open | Bound output and terminate process trees on cancellation or timeout. |
| VL-018a | Open | Mount inputs read-only and deny network access. Exercise both restrictions. |
| VL-018b | Open | Enforce memory and CPU budgets. Distinguish resource failure from timeout. |
| VL-008a | Open | Decode pinned Kani reports. Reject truncated and unknown formats. |
| VL-008b | Open | Match harness and assertion IDs. Require covers and complete unwind checks. |
| VL-010a | Open | Fingerprint source, features and lockfiles. Test tracked and untracked edits. |
| VL-010b | Open | Bind tool, policy and specification digests. Reject a changed tool. |
| VL-011a | Open | Reconcile expected obligations. Block missing, duplicate and unexpected results. |
| VL-011b | Open | Reject stale evidence, weaker bounds, unapproved assumptions and inconclusive results. |
| VL-012a | Open | Store immutable raw outputs and normalized evidence. Detect digest mismatch. |
| VL-012b | Open | Replay a clean snapshot and compare the obligation set. |
| VL-009d | Open | Wire check and gate to the trusted run. Test each documented exit code. |
| VL-013a | Open | Export human and JSON reports with assumptions and bounded scope. Validate JSON. |
| VL-013b | Open | Export SARIF and reject unsafe source locations. |

## OCIP demonstration

| ID | State | Deliverable and acceptance test |
| --- | --- | --- |
| VL-014a | Open | Review transport and protocol sources or label the demonstration fixture explicitly. |
| VL-014b | Open | Approve claims, including valid transition acceptance, exact counters and pending cap. |
| VL-015a | Open | Compare envelope parsing with an independent decoder at length and flag boundaries. |
| VL-015b | Open | Test valid, rejected, terminal and overflowing session transitions. |
| VL-016a | Open | Collect P01–P04 evidence including incomplete and maximum-length cases. |
| VL-016b | Open | Collect P05, P06, P08 and positive transition evidence. Reject an always-failing reducer. |
| VL-017a | Open | Detect at least ten seeded defects and identify the rejecting obligation for each. |
| VL-017b | Open | Run ten minutes of fuzz smoke tests and replay saved regressions. |
| VL-017c | Open | Compare incremental and one-shot decoding for every bounded split position (P07). |
| VL-017d | Open | Model strict release authorization and reject premature output (P09). |

## Agent and release

| ID | State | Deliverable and acceptance test |
| --- | --- | --- |
| VL-019a | Open | Restrict candidate writes to scratch helpers. Test traversal and symlink rejection. |
| VL-019b | Open | Reject changed assumptions and indirect assertion weakening with adversarial fixtures. |
| VL-020a | Open | Exercise a deterministic provider with retry, time and repeated-error limits. |
| VL-020b | Open | Evaluate an opt-in local provider on five reviewed tasks with independent reruns. |
| VL-023a | Open | Separate protected policy and artifact collection from untrusted PR execution. Test tampering. |
| VL-023b | Open | Recheck on a clean pinned Linux worker and record cold and warm time and memory. |
| VL-024a | Open | Verify namespace, licensing, dependencies, SBOM and release ownership. |
| VL-024b | Open | Reproduce installation and three examples from published instructions on a clean worker. |
| VL-024c | Open | Review alpha criteria, record explicit approval and validate signed release checksums. |

## Optional research and later releases

| ID | State | Deliverable and acceptance test |
| --- | --- | --- |
| VL-003a | Open | Pin a compatible Hax stack and capture LLBC extraction or a reproducible blocker. |
| VL-003b | Open | Build one Lean theorem and record its dependencies or compatibility blocker. |
| VL-021a | Open | Distinguish extraction from theorem success. Reject partial extraction. |
| VL-021b | Open | Verify theorem identity and reject unapproved axioms and placeholders. |
| VL-022a | Open | Compare one reviewed Lean claim with Kani over the shared domain. |
| VL-025a | Open | Prototype Verus diagnostics and reject trusted-body bypass fixtures. |
| VL-026a | Open | Review Creusot distribution constraints and test incomplete Why3 obligations. |
| VL-027a | Open | Pin Charon inventory schema and reject partial exports. |
