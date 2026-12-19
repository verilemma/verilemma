# Evidence and policy

## Local source identity

The fingerprint command reads a stable local directory. Version 1 hashes length-prefixed fields using SHA-256, including the exact manifest bytes, profile, sorted relative paths, directory entries, file contents and Unix executable bits. It includes untracked and ignored files. Only the root entries .git, .local-history and target are reserved and skipped. Keep source inputs outside those entries.

Symbolic links, non-UTF-8 paths and special files outside the exclusions fail the scan. The digest does not cover external dependencies or concurrent changes. A trusted run still requires an isolated immutable snapshot. Matching hashes alone cannot establish that a verifier ran.

## Reviewed inputs

Inputs::capture binds the source fingerprint to policy bytes, specification bytes and a map from tool roles to binary digests. Supply actual regular files for every required role, including the compiler, translator and solver. The coordinator must obtain its expected inventory independently. Comparison rejects a missing or extra role and identifies a changed binary. A tool name or version string cannot replace its byte digest.

## Local evidence store

Store::put saves exact bytes under a SHA-256 filename using exclusive creation. Existing files are verified before reuse. Store::save serializes a versioned run envelope only after checking both raw streams of every observation. Store::load takes a separately trusted digest, checks the envelope and checks every referenced stream again. A partial write or a corrupt object fails closed and requires operator recovery. A trusted directory and independent expected digest are essential. These files are not signed or protected from the filesystem owner.

Only recorded findings can be stored in this initial format. A missing finding must block reconciliation. Storage integrity does not establish that a report came from an authorized backend.

## Obligation reconciliation

The policy crate selects expected properties from a caller-supplied profile. It matches each property ID and exact harness entry once and returns pairs in stable ID order. Unknown profiles and incomplete, duplicated, extra or substituted observations are errors. Matching the set is only a structural check. Negative findings are retained for evaluation.

## Reviewing a run

Review::prepare obtains the expected profile, fresh run ID, source digest, manifest, reviewed lock, binaries and harness reader from the coordinator. Review::evaluate requires identity equality, exact obligation and cover sets, a successful process and finding, complete unwinding and at least the requested unwind limit. Version 1 allows no additional assumptions. Supply only independently authenticated collector results. Use a new unpredictable ID for each run. The library compares IDs but does not create them or prevent reuse by the caller.

The review tests use mock observations. They do not establish a Kani result. No public merge gate is enabled until there is a trusted collector and execution path.

## Inspecting recorded observations

The report reader takes an existing directory and a 64-digit hex run digest, optionally prefixed with `sha256:`. It checks the envelope and all referenced streams before writing output. Text reports escape untrusted labels. JSON schema version 1 includes the evidence digest, the normalized run and `policy_evaluated: false`. Raw streams remain in the store. A missing domain is displayed as unspecified and blocks policy review. The reported domain must exactly match the reviewed contract.

For a runnable, deliberately synthetic failure see the [report walkthrough](../../README.md#inspect-an-example-report).

## Replaying a reviewed run in Rust

Use `verilemma::Replay::run` with an independently trusted baseline digest, an external evidence store and a fresh coordinator-issued ID. Supply the reviewed manifest, contract lock, profile and tool paths. The root is the manifest directory. Keep the source stable while it is copied and keep the system temporary directory outside it.

The library copies the same entries it fingerprints and checks the copy. It reviews the stored baseline before calling the collector. The collector receives the temporary path and fresh ID and returns a new stored run digest. Mount the copy read-only and send build products to separate scratch space. The library checks the tree again, rejects newly created reserved entries, rechecks tool identities and evaluates the new run against the same obligations. Record order may differ.

The collector controls actual execution. Before-and-after checks cannot detect transient edits or authenticate a collector. The [integration tests](../../crates/verilemma/tests/replay.rs) use synthetic observations. A successful replay alone cannot authorize a merge.

## SARIF diagnostics

Use `cargo verilemma report --store "$STORE" --run "$RUN_DIGEST" --format sarif > results.sarif`. The output follows [SARIF 2.1.0](https://json.schemastore.org/sarif-2.1.0.json). The run contains the evidence digest, ID, profile and policyEvaluated=false. Each observation includes the recorded domain, unwind bound, coverage and assumptions. Counterexamples are errors. Interrupted or incomplete checks require review. Clean bounded successes have kind pass and level none.

For supported Kani exports the renderer points to a failed harness assertion or the harness declaration. It accepts only relative .rs paths with ASCII letters, digits, underscores, dots and hyphens in nonempty segments. Trailing dots, traversal and URI escapes are rejected. It never opens a source path from a report. Interrupted runs and unstructured logs omit locations. Malformed structured reports or unsafe locations abort the entire export before any output.
