# Development ledger

Each row is one deliverable. Task IDs are stable across [milestones](../../README.md#milestones). Work within each milestone in dependency order. Independent work may move ahead. **Done** requires a dated entry in [the journal](journal.md) with implementation notes, a test command, observed results and remaining limitations. **Blocked** requires a reason in the journal. Other states are **Open** and **Active**.

## Foundation and first backend

| ID | State | Deliverable and acceptance test |
| --- | --- | --- |
| VL-001a | Done | Establish English knowledge base and validate task records locally. |
| VL-001b | Done | Document crate boundaries and identify untrusted inputs before execution. |
| VL-001c | Blocked | Record maintainer approval and ownership rules for policy and tool changes. |
| VL-001d | Done | Provide a Rust library entry point and demonstrate project-independent planning without the CLI. |
| VL-001e | Done | Replace the standalone development plan with English README milestones and audit documentation and comments. |
| VL-001f | Done | Publish the brand assets, theme-aware README logo and repository preview artwork. |
| VL-004a | Done | Build the locked Rust workspace and pass formatting and strict lint checks. |
| VL-004b | Done | Run the repository checks on Linux CI and retain the job result. |
| VL-004c | Done | Set up task commits and verify that main and dev preserve the bootstrap history locally. |
| VL-004d | Done | Publish main and dev and confirm both upstream branch tips. |
| VL-002a | Done | Compare byte addition against a widened reference for every input pair. |
| VL-002b | Done | Pin Kani, compiler and CBMC on Linux and record versions and digests. |
| VL-002c | Done | Run both arithmetic harnesses and a deliberate failing variant with the pinned backend. |
| VL-002d | Done | Freeze raw pass, failure, timeout, insufficient unwind and unreachable cover outputs. |
| VL-005a | Done | Parse the planning subset and reject unknown keys and unsupported versions. |
| VL-005b | Done | Reject duplicate or missing requirements and resolve deterministic profile plans. |
| VL-005c | Done | Bind each contract to an approved assertion, input domain and required covers. Reject a changed assertion. |
| VL-005d | Done | Validate workspace, target, feature and resource settings against a versioned schema. |
| VL-009a | Done | Exercise list and plan through direct and Cargo-style invocations. |
| VL-009b | Done | Add doctor with explicit diagnostics for a missing or mismatched backend. |
| VL-009c | Done | Add init and verify it preserves existing manifests. |

## Execution and policy

| ID | State | Deliverable and acceptance test |
| --- | --- | --- |
| VL-006a | Done | Resolve package and target via Cargo metadata. Reject ambiguous targets. |
| VL-006b | Done | Compare production and verification configuration. Reject unapproved conditional substitutions. |
| VL-006c | Done | Carry workspace package, target and feature selection through check and gate and verify two Cargo members. |
| VL-018c | Done | Run project harnesses in a restricted Linux container with a pinned image and retained CI diagnostics. |
| VL-018d | Done | Enforce reviewed Linux memory, deadline and concurrency limits and preserve deterministic record order. |
| VL-007a | Done | Separate process status, verification outcome and policy decision. Test a mock backend. |
| VL-007b | Done | Bound output and terminate process trees on cancellation or timeout. |
| VL-018a | Done | Mount inputs read-only and deny network access. Exercise both restrictions. |
| VL-018b | Done | Enforce memory and CPU budgets. Distinguish resource failure from timeout. |
| VL-008a | Done | Decode pinned Kani reports. Reject truncated and unknown formats. |
| VL-008b | Done | Match harness and assertion IDs. Require covers and complete unwind checks. |
| VL-008c | Done | Bind a project-specific Kani export to reviewed assertion and cover sites and fingerprint its raw streams. |
| VL-010a | Done | Fingerprint source, features and lockfiles. Test tracked and untracked edits. |
| VL-010b | Done | Bind tool, policy and specification digests. Reject a changed tool. |
| VL-011a | Done | Reconcile expected obligations. Block missing, duplicate and unexpected results. |
| VL-011b | Done | Reject stale evidence, weaker bounds, unapproved assumptions and inconclusive results. |
| VL-012a | Done | Store immutable raw outputs and normalized evidence. Detect digest mismatch. |
| VL-012b | Done | Replay a clean snapshot and compare the obligation set. |
| VL-009e | Done | Expose the fixed Kani experiment through the CLI and propagate runner failures. |
| VL-009d | Done | Wire check and gate to the trusted run. Test each documented exit code. |
| VL-009f | Done | Exercise check and gate on a standalone Rust package with a real native Kani worker. |
| VL-013a | Done | Export human and JSON reports with assumptions and bounded scope. Validate JSON. |
| VL-013b | Done | Export SARIF and reject unsafe source locations. |

## OCIP test suite only

| ID | State | Deliverable and acceptance test |
| --- | --- | --- |
| VL-014a | Done | Document the test-only scope of the OCIP reference fixture. |
| VL-014b | Done | Document fixture expectations, including valid transition acceptance, exact counters and pending cap. |
| VL-015a | Done | Compare envelope parsing with an independent decoder at length and flag boundaries. |
| VL-015b | Done | Test valid, rejected, terminal and overflowing session transitions. |
| VL-016a | Done | Collect P01–P04 evidence including incomplete and maximum-length cases. |
| VL-016b | Done | Collect P05, P06, P08 and positive transition evidence. Reject an always-failing reducer. |
| VL-017a | Done | Detect at least ten seeded defects and identify the rejecting obligation for each. |
| VL-017b | Done | Run ten minutes of fuzz smoke tests and replay saved regressions. |
| VL-017c | Done | Compare incremental and one-shot decoding for every bounded split position (P07). |
| VL-017d | Done | Model strict release authorization and reject premature output (P09). |

## Agent and release

| ID | State | Deliverable and acceptance test |
| --- | --- | --- |
| VL-019a | Done | Restrict candidate writes to scratch helpers. Test traversal and symlink rejection. |
| VL-019b | Done | Reject changed assumptions and indirect assertion weakening with adversarial fixtures. |
| VL-020a | Done | Exercise a deterministic provider with retry, time and repeated-error limits. |
| VL-020b | Done | Evaluate an opt-in local provider on five reviewed tasks with independent reruns. |
| VL-023a | Done | Separate protected policy and artifact collection from untrusted PR execution. Test tampering. |
| VL-023b | Done | Recheck on a clean pinned Linux worker and record cold and warm time and memory. |
| VL-024a | Blocked | Verify namespace, licensing, dependencies, SBOM and release ownership. |
| VL-024b | Done | Reproduce installation and three examples from published instructions on a clean worker. |
| VL-024c | Blocked | Review alpha criteria, record explicit approval and validate signed release checksums. |
| VL-024d | Done | Prepare alpha package metadata and pin internal dependencies without enabling uploads. |
| VL-024e | Done | Rehearse publication offline, verify packaged contents and exercise the packaged CLI. |
| VL-024f | Done | Confirm a ten-package crates.io dry run on a clean hosted worker without uploading. |
| VL-024g | Done | Draft the GitHub prerelease notes and validate the source walkthrough. |
| VL-024h | Done | Prepare reviewable alpha artifacts from a clean revision and document first publication. |
| VL-024i | Done | Consolidate eight components into library modules and migrate CLI, examples and tests. |
| VL-024j | Done | Audit both packaged targets, rehearse installation and revise the publication runbook. |
| VL-024k | Done | Verify published archives, install the CLI and test a standalone registry consumer. |

## Optional research and later releases

| ID | State | Deliverable and acceptance test |
| --- | --- | --- |
| VL-003a | Done | Pin a compatible Hax stack and capture LLBC extraction or a reproducible blocker. |
| VL-003b | Done | Build one Lean theorem and record its dependencies or compatibility blocker. |
| VL-021a | Done | Distinguish extraction from theorem success. Reject partial extraction. |
| VL-021b | Done | Verify theorem identity and reject unapproved axioms and placeholders. |
| VL-022a | Done | Compare one reviewed Lean claim with Kani over the shared domain. |
| VL-025a | Done | Prototype Verus diagnostics and reject trusted-body bypass fixtures. |
| VL-026a | Done | Review Creusot distribution constraints and test incomplete Why3 obligations. |
| VL-027a | Done | Pin Charon inventory schema and reject partial exports. |
