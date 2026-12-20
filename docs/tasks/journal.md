# Development journal

Append a dated record for each completed or blocked task. Use the same fields on subsequent attempts. Test results below were observed locally on Apple Silicon macOS with Rust 1.95.0 unless stated otherwise.

## VL-001a · 2026-12-19
- Change — Added the engineering index, work ledger and consistency checker.
- Test — `python3 scripts/check_tasks.py`
- Result — All task records passed the structural checks.
- Limits — The checker validates record structure. Reviewers assess the evidence.

## VL-001b · 2026-12-19
- Change — Recorded dependency direction, planned trust boundaries and execution risks.
- Test — `cargo tree --locked -p verilemma-core`
- Result — Only the core package was listed.
- Limits — Ownership approval and runtime isolation remain open.

## VL-004a · 2026-12-19
- Change — Added the pinned workspace, lockfile, local checks and CI definition.
- Test — `sh scripts/check.sh`
- Result — Formatting, Clippy with warnings denied, seven Rust tests and ledger checks passed.
- Limits — No remote CI run. Local Git initialization was denied by workspace permissions.

## VL-002a · 2026-12-19
- Change — Added checked byte addition and two candidate symbolic harnesses.
- Test — `cargo test --locked -p minimal-arithmetic`
- Result — One test passed across all 65,536 ordered input pairs.
- Limits — Ordinary Rust tests exclude cfg(kani) code.

## VL-002b · 2026-12-19
- Change — Probed local backend availability before choosing a toolchain lock.
- Test — `cargo kani --version`
- Result — Blocked. Cargo reported no such command on this macOS host.
- Limits — A Linux worker with a verified Kani installation is needed for the planned baseline.

## VL-005a · 2026-12-19
- Change — Added strict TOML decoding and version checks for declarations and profiles.
- Test — `cargo test --locked -p verilemma-config rejects_invalid`
- Result — One table-driven test rejected all 14 invalid inputs across decoding and validation.
- Limits — Unsupported manifest fields trigger errors until implemented.

## VL-005b · 2026-12-19
- Change — Validated all profile references and indexed declarations by ID.
- Test — `cargo test --locked -p verilemma-config`
- Result — Two tests passed including sorted CI selection, smoke selection and unknown profile rejection.
- Limits — No source resolution or proof binding yet.

## VL-009a · 2026-12-19
- Change — Added Cargo and direct entry points for list and plan.
- Test — `cargo test --locked -p cargo-verilemma` and the README walkthrough.
- Result — Four tests passed. Cargo printed ADD-01 followed by ADD-02 for the CI plan.
- Limits — Success indicates manifest processing only.

## VL-004c · 2026-12-19
- Change — Reconstructed the bootstrap work as separate task commits, selected dev for development and added an Unreleased changelog.
- Test — `git fsck --full && git branch -v` with GIT_DIR pointing to .local-history/repo.git.
- Result — Integrity checks passed. Both branches shared the VL-009a bootstrap commit before the workflow changes.
- Limits — The sandbox blocks the standard .git path. This checkout uses separate local metadata.

## VL-004d · 2026-12-19
- Change — Configured origin as https://github.com/verilemma/verilemma.git and attempted to publish both branches.
- Test — `git push -u origin main dev` and a GitHub repository metadata lookup.
- Result — Blocked. Shell Git could not resolve github.com and the GitHub connector returned 404.
- Limits — Remote history and permissions remain unknown. Inspect remote refs before retrying and preserve existing commits.

## VL-009c · 2026-12-19
- Change — Added exclusive starter manifest creation, a packaged template, CLI regression coverage and a README directory guide.
- Test — `cargo test --locked -p cargo-verilemma --test init`, `sh scripts/check.sh` and the README init, list and plan commands in a temporary directory.
- Result — Eight Rust tests passed. The new test covered default and custom paths, preservation of edits and missing parent directories. The walkthrough planned EXAMPLE-01.
- Limits — The starter uses placeholders and does not resolve Rust symbols or run Kani.

## VL-004d · 2026-12-19
- Change — Published main and dev from the SHA-256 conversion and documented the repository object format.
- Test — Maintainer ran `git --git-dir=.local-history/sha256.git push -u origin main dev`. Checked `git branch -vv`, `git fsck --full` and compared each branch with its remote-tracking ref using `git rev-parse`.
- Result — GitHub accepted both new branches. Local tracking refs matched main at 75c2514 and dev at 864eed1 immediately after publication. Integrity checks passed.
- Limits — Confirmation uses the maintainer's push output and local tracking refs. The sandbox could not independently query GitHub.

## VL-005c · 2026-12-19
- Change — Added contract lock comparisons before plan output and separated the arithmetic harness from its implementation.
- Test — `sh scripts/check.sh` and `cargo run --locked -p cargo-verilemma -- plan --manifest-path examples/minimal-arithmetic/verilemma.toml --contracts examples/minimal-arithmetic/contracts.lock`.
- Result — Twelve tests passed including changed assertions, domains, cover removal, altered bounds and invalid lock entries. The example displayed both contracts.
- Limits — Matching assumes a trusted lock and stable local files. It does not prove the declared assertions or execute Kani.

## VL-005d · 2026-12-19
- Change — Added optional workspace and Kani tables to manifest v1, validated selection consistency and displayed requested settings during planning.
- Test — `sh scripts/check.sh`.
- Result — Fourteen tests passed, including backward compatibility and twelve invalid settings cases.
- Limits — Target validation is syntactic. Cargo resolution and execution budgets are separate tasks.

## VL-007a · 2026-12-19
- Change — Added separate adapter and executor interfaces with typed process status, findings and eligibility decisions.
- Test — `cargo test --offline -p verilemma-backend` and `sh scripts/check.sh`.
- Result — Four mock tests and eighteen total workspace tests passed. Partial output was never decoded after interruption and a nonzero exit retained its counterexample.
- Limits — No external backend or policy gate runs. Single-obligation eligibility is an intermediate decision.

## VL-007b · 2026-12-19
- Change — Added a Unix executor with bounded shared output, process groups, deadline checks and cancellation. Fixed a macOS cleanup race discovered by the output overflow test.
- Test — `cargo test -q --locked -p verilemma-executor --test process` three times and `sh scripts/check.sh`.
- Result — All five process tests passed on each rerun. All 23 workspace tests passed, including cancellation and a descendant holding inherited pipes after its parent exited.
- Limits — Trusted tools only. Process groups cannot contain a child that deliberately starts a new session. Linux CI and isolation remain outstanding.

## VL-006a · 2026-12-19
- Change — Added opt-in Cargo discovery with frozen metadata and explicit workspace membership, feature and target selection.
- Test — `sh scripts/check.sh` and `cargo run --offline -p cargo-verilemma -- plan --manifest-path examples/minimal-arithmetic/verilemma.toml --cargo-manifest-path Cargo.toml --contracts examples/minimal-arithmetic/contracts.lock`.
- Result — All 27 tests passed. Both arithmetic properties resolved to the library source. Tests rejected ambiguous binary and library roots, missing members, undeclared features and malformed metadata.
- Limits — Resolves crate targets only. Function resolution, target triple compatibility and conditional compilation equivalence remain separate.

## VL-009b · 2026-12-19
- Change — Added a bounded Unix doctor command for Kani availability and optional exact semantic version comparison.
- Test — `cargo run --offline -p cargo-verilemma -- doctor` and `sh scripts/check.sh`.
- Result — The actual missing Kani installation produced exit 4. All 29 tests passed, including fixture-based matching, mismatched, malformed and missing tool responses.
- Limits — A real successful version response still needs confirmation against the pinned Linux installation. A version probe does not verify the solver or binary identity.

## VL-010a · 2026-12-19
- Change — Added a deterministic local source fingerprint and CLI command.
- Test — `sh scripts/check.sh`
- Result — All 32 tests passed including tracked, untracked, renamed and lockfile mutations.
- Limits — A stable tree is required. No immutable snapshot is created.

## VL-010b · 2026-12-19
- Change — Bound the source digest to policy, specification and a named binary inventory.
- Test — `sh scripts/check.sh`
- Result — All 34 tests passed, including replacement of a binary at the same path.
- Limits — The caller must supply an independently trusted inventory and stable files.

## VL-012a · 2026-12-19
- Change — Stored raw streams and normalized observations under write-once content addresses.
- Test — `sh scripts/check.sh`
- Result — All 37 tests passed including binary stream round trips, altered metadata, missing output and corrupted object reuse.
- Limits — A trusted directory and independent root digest are required. No signing or filesystem access control is implemented.

## VL-011a · 2026-12-19
- Change — Added deterministic one-to-one matching against an independently selected profile.
- Test — `sh scripts/check.sh`
- Result — All 40 tests passed including empty sets, duplicate substitution, extra IDs, missing IDs and wrong harnesses.
- Limits — A structural match is not an acceptance decision.

## VL-011b · 2026-12-19
- Change — Implemented independent preparation and evaluation of bounded run requirements.
- Test — `sh scripts/check.sh`
- Result — All 45 tests passed. A stored mock fixture matched while stale identities, weaker bounds, added assumptions, incomplete coverage and non-success outcomes were rejected.
- Limits — The coordinator must provide freshness and trusted evidence. No public merge gate is wired.

## VL-013a · 2026-12-19
- Change — Added a read-only report command and a synthetic counterexample walkthrough. Enforced recorded domain equality during review.
- Test — `sh scripts/check.sh`
- Result — All 48 tests passed, including JSON round-trip validation, raw stream corruption and domain substitution. Both example reports preserved the counterexample.
- Limits — This command reports observations without evaluating policy or authenticating collectors.

## VL-014a · 2026-12-19
- Change — Reserved tests/fixtures/ocip and separated protocol expectations from the arithmetic backend baseline.
- Test — `sh scripts/check.sh`
- Result — 48 Rust tests passed. The fixture directory is outside workspace crate membership.
- Limits — Protocol cases and reference functions remain separate test tasks.

## VL-018a · 2026-12-19
- Change — Implemented a read-only input mount, network denial, non-root execution and cleanup after timeouts.
- Test — `sh scripts/check.sh`
- Result — 48 Rust and three Python tests passed. Neither Docker context had a running daemon and Docker Desktop startup failed.
- Limits — Blocked pending the live Linux isolation probe. Argument and cleanup tests alone cannot demonstrate sandbox enforcement.

## VL-018b · 2026-12-19
- Change — Added resource settings, an in-container cgroup v2 probe and explicit out-of-memory handling.
- Test — `sh scripts/check.sh`
- Result — 48 Rust and five Python tests passed, including simulated OOM, nonzero exit and timeout states.
- Limits — Blocked until a Linux Docker host confirms the configured limits.

## VL-002b · 2026-12-19
- Change — Selected Kani 0.68.0 and the upstream nightly, and added an image builder and inventory collector.
- Test — `sh scripts/check.sh`
- Result — 48 Rust and six Python tests passed. cargo kani --version failed locally and the offline registry lacks kani-verifier 0.68.0.
- Limits — Blocked pending the real Linux image build, captured compiler and CBMC digests and review.

## VL-002c · 2026-12-19
- Change — Added a push-triggered Linux smoke experiment with isolated harnesses, outcome checks and retained diagnostics.
- Test — `sh scripts/check.sh`
- Result — 48 Rust and nine Python tests passed. The staged native arithmetic test passed. The live smoke command stopped at Docker connection.
- Limits — Blocked pending actual Kani runs. The synthetic parser tests establish no proof result.

## VL-014b · 2026-12-19
- Change — Defined fixture expectations, including positive acceptance, exact counters and boundary choices.
- Test — `sh scripts/check.sh`
- Result — 48 Rust and nine Python tests passed. The fixture remains independent of the production crates.
- Limits — These choices are test conventions, not reviewed external protocol requirements.

## VL-015a · 2026-12-19
- Change — Added a test-only parser, independent reference decoder and standalone Rust test script.
- Test — `sh scripts/check.sh`
- Result — 48 workspace tests, nine Python tests and three OCIP tests passed. The differential matrix exercised 138,240 combinations.
- Limits — Only the synthetic framing model is exercised. No transport integration or proof is claimed.

## VL-015b · 2026-12-19
- Change — Added a test-only session transition and widened arithmetic oracle.
- Test — `sh scripts/check.sh`
- Result — 48 workspace tests, nine Python checks and six OCIP tests passed. Session coverage includes 256 counter combinations.
- Limits — Test-only single transition semantics. No production OCIP dependency or formal evidence.

## VL-002b · 2026-12-19
- Change — Pinned the two Kani archive sets, nightly Rust components and installed binary hashes. Fixed doctor to handle the observed Kani and CBMC version lines.
- Test — `python3 -B scripts/kani/provision.py TARGET DEST --cache target/archives` for both targets, native inventory comparison, `cargo verilemma doctor --expect-kani 0.68.0` and `sh scripts/check.sh`.
- Result — Both installations matched the archive and binary digests. Native doctor and inventory passed, as did 54 Rust and nine Python tests.
- Limits — Blocked on live Linux execution. Linux files were checked from macOS. Docker Desktop did not start.

## VL-002c · 2026-12-19
- Change — Added a separately invoked native arithmetic runner and enabled exact harness selection and Kani JSON exports in both runners.
- Test — `python3 -B scripts/kani/native.py --toolchain target/kani-host --output target/native-first` and `sh scripts/check.sh`.
- Result — Actual Kani 0.68.0 and CBMC 6.11.0 on macOS arm64 passed exact_sum (35 checks, one satisfied cover) and overflow (34 checks, one satisfied cover). The deliberate assertion failed with exit 1 and VL_EXPECTED_OVERFLOW_FAILURE.
- Limits — Native results apply to this fixture with default unwind 1 on this platform. Linux sandbox validation is pending.

## VL-002d · 2026-12-19
- Change — Captured six unmodified Kani JSON exports with a source and output digest index.
- Test — `TMPDIR=/private/tmp python3 -B scripts/kani/capture.py --toolchain target/kani-host --output target/exports-068` and `sh scripts/check.sh`.
- Result — Both positive cases returned 0, the negative control, timeout and insufficient unwind returned 1. The unreachable cover returned 0 with Unsatisfiable status. All six export hashes matched.
- Limits — The captures are native macOS regression data, not Linux evidence.

## VL-008a · 2026-12-19
- Change — Added a Rust decoder for pinned single-harness Kani 0.68.0 schema 1.0 reports.
- Test — `cargo test --offline -p verilemma-kani` and `sh scripts/check.sh`.
- Result — All six live captures decoded. Truncation, wrong versions, duplicate IDs, mismatched totals and inconsistent harnesses were rejected. 56 Rust and ten Python tests passed.
- Limits — Only the observed arithmetic check categories are supported. Decoding does not establish acceptance.

## VL-008b · 2026-12-19
- Change — Added host-side Rust validation for exact harness, assertion and cover sites, exit status, architecture, timeouts and unwind failures in both experiment runners.
- Test — `sh scripts/check.sh` and `python3 -B scripts/kani/native.py --toolchain target/kani-host --output target/native-checked`.
- Result — 60 Rust and ten Python tests passed. Fresh runs matched both required positive obligations and the named negative control. The impossible cover with process exit 0 was classified as unreachable.
- Limits — These bindings cover only the pinned arithmetic experiment. The runner controls the unwind flag because the export alone does not attest invocation options.

## VL-018a · 2026-12-19
- Change — Check identity, capability sets, no-new-privileges, active interfaces and routes. Allow dormant tunnel devices only when down.
- Test — Ran ISOLATION_PROBE with the worker flags via `docker run --rm --platform linux/amd64` and `sh scripts/check.sh`.
- Result — UID and GID were 10001, capability sets were empty, input writes failed, scratch writes succeeded and only loopback was up. IPv4 and IPv6 route checks passed. 60 Rust and 11 Python tests passed.
- Limits — Docker Desktop on Apple Silicon ran the Linux image. This checks the trusted fixture only.

## VL-018b · 2026-12-19
- Change — Require zero additional swap and exactly 1 GiB of scratch alongside the CPU, memory and process limits.
- Test — Ran RESOURCE_PROBE with the worker flags via `docker run --rm --platform linux/amd64` and `sh scripts/check.sh`.
- Result — The live kernel reported two CPUs of quota, 4 GiB of memory, zero swap, 256 processes and 1 GiB scratch. The unit suite distinguished OOMKilled, exit 137 and subprocess timeout.
- Limits — The probe read enforced limits. No live out-of-memory kill was induced.

## VL-002b · 2026-12-19
- Change — Recorded the local Linux image ID and measured results in the [Kani runbook](../engineering/kani.md).
- Test — Built the three-file context with `docker build --platform linux/amd64`, ran the inventory and three fixture invocations with `docker run --rm`, then ran validate_inventory, check_export, validate and `sh scripts/check.sh`.
- Result — Kani 0.68.0, rustc 1.100.0-nightly (8925ea358) and CBMC 6.11.0 matched the lock, including all four binary hashes. Both positive harnesses passed and the intended negative control produced a counterexample.
- Limits — Docker Desktop emulated linux/amd64. Local Python lacked Docker socket access, so the stages ran separately. CI lifecycle and artifact review remain outstanding.

## VL-004b · 2026-12-19
- Change — Retain the Linux workspace check log for 14 days under the commit ID and propagate pipeline failures.
- Test — `gh run list --repo verilemma/verilemma --branch dev --limit 4`, `curl -sS 'https://api.github.com/repos/verilemma/verilemma/actions/runs?branch=dev'` and `sh scripts/check.sh`.
- Result — The Actions API returned 404 for dev and the GitHub CLI lacked authentication. Local checks passed.
- Limits — Blocked until the Linux job conclusion and artifacts can be inspected. Local checks cannot establish remote CI success.

## VL-006b · 2026-12-19
- Change — Pin the reviewed workspace, package and source bytes for the arithmetic worker. Align scratch package metadata and lints and reject local Cargo overrides and implicit build scripts.
- Test — `python3 -B scripts/kani/native.py --toolchain target/kani-host --output target/kani-006b` and `sh scripts/check.sh`.
- Result — Both positive harnesses passed and the negative control failed as expected. Tests rejected conditional substitutions in both files, manifest edits, a build script and Cargo configuration.
- Limits — Strict allowlist for the dependency-free arithmetic runner only. External build environments and general Cargo feature equivalence remain outside this check.

## VL-009e · 2026-12-19
- Change — Split the fixed experiment launcher from VL-009d. Added kani-smoke, a bounded Unix launcher with Docker by default, explicit native opt-in and a required three-case summary. Route the Linux smoke workflow through the CLI.
- Test — `cargo run --locked -q -p cargo-verilemma -- kani-smoke --native-toolchain target/kani-host --output target/kani-cli-009e`, `target/debug/cargo-verilemma kani-smoke --output target/kani-docker-009e` and `sh scripts/check.sh`.
- Result — Native Kani verified both positive harnesses and produced the expected counterexample. Docker socket denial returned 4. Separate linux/amd64 worker invocations passed the same textual and Rust checks. 61 Rust and 13 Python tests passed, including simulated runner failures and incomplete summaries.
- Limits — Only the fixed trusted fixture is supported. The Docker lifecycle through the CLI still needs CI confirmation. No policy decision or general check command is enabled.

## VL-001d · 2026-12-19
- Change — Introduced the verilemma crate as a reusable entry point for Rust callers and documented a local dependency.
- Test — `cargo test --offline -p verilemma --doc` and `sh scripts/check.sh`.
- Result — The bounded queue example selected its own property and rejected an unknown profile without invoking a backend.
- Limits — Unpublished development API. The example only exercises planning.

## VL-012b · 2026-12-19
- Change — Added disposable source snapshots and a Rust replay API that reviews stored baseline and candidate observations against the same profile, contracts, tools and source.
- Test — `cargo test --offline -p verilemma` and `sh scripts/check.sh`.
- Result — Five replay tests passed. Reordering was accepted. Stale IDs, missing obligations, collector errors, source edits, tool changes and reserved outputs were rejected. The full suite passed 67 Rust and 13 Python tests.
- Limits — Synthetic collector results exercise the replay protocol. The caller supplies trusted execution, unique IDs, stable input and worker isolation.

## VL-008c · 2026-12-19
- Change — Added optional reviewed Kani locations to contract locks and a Rust adapter that maps one execution into a normalized record with raw stream digests.
- Test — `cargo test --offline -p verilemma-kani` and `sh scripts/check.sh`.
- Result — The captured exact_sum export matched. Invalid locations, absent bindings and target substitution failed. A timed-out invocation could not reuse successful output.
- Limits — One reviewed cover per property. The coordinator remains responsible for enforcing the invocation and retaining the streams.

## VL-009d · 2026-12-19
- Change — Added check and gate with a pinned external worker, fresh coordinator IDs, snapshot checks, stored streams, raw export revalidation and policy review.
- Test — `cargo test --locked -p cargo-verilemma --test check` and `sh scripts/check.sh`.
- Result — 73 Rust and 13 Python tests passed. Simulated workers exercised success, counterexample, timeout, stale IDs, changed inputs, changed tools and altered records. Internal failure mapping was unit-tested.
- Limits — Unix worker protocol v1 requires independently trusted execution and does not support workspace or backend overrides. Captured exports exercise the protocol without establishing fresh solver evidence.

## VL-009f · 2026-12-19
- Change — Added a standalone counter package, native macOS arm64 Kani worker, live mutation walkthrough and property-specific counterexample diagnostics.
- Test — `sh scripts/kani/test-project.sh`, `cargo fmt --manifest-path examples/bounded-counter/Cargo.toml -- --check` and `sh scripts/check.sh`.
- Result — Kani 0.68.0 and CBMC 6.11.0 verified COUNT-01 with its cover. Check and gate returned 0. Switching the disposable copy to wrapping addition caused stale evidence rejection with 4, then a counterexample with 2 from both commands. The workspace passed 73 Rust and 15 Python tests.
- Limits — The live run used a trusted local macOS arm64 project without isolation. Linux worker integration and protected CI remain separate work.

## VL-006c · 2026-12-19
- Change — Introduced a versioned workspace invocation, target comparison, feature selection and a two-package example with feature-gated proofs.
- Test — `sh scripts/kani/test-workspace.sh`, `sh scripts/kani/test-project.sh`, `cargo fmt --manifest-path examples/feature-workspace/Cargo.toml --all -- --check` and `sh scripts/check.sh`.
- Result — Native Kani checked two obligations for ci and one for quick. Gate accepted both fresh runs. Target mismatch failed, and the standalone mutation test retained its expected failures. 74 Rust and 16 Python tests passed.
- Limits — Backend limit overrides remain unsupported. Native execution assumes a trusted project and local installation.

## VL-018c · 2026-12-19
- Change — Added a Linux project launcher, pinned helper hashes, image-aware tool identity, isolated staging, workflow artifact collection and regression coverage for two Linux exports.
- Test — Ran the commands from `linux_worker.docker_args` with `docker run --rm --platform linux/amd64` for both members, repeated demo-limits with all features and no features, then ran `sh scripts/kani/test-workspace.sh target/kani-docker-local` and `sh scripts/check.sh`.
- Result — Both members passed and satisfied their covers with proofs enabled. All features passed and missing proofs exited 1. Replaying the exports accepted both obligations and rejected an altered image ID. 75 Rust and 20 Python tests passed.
- Limits — Docker Desktop ran individual commands. The CLI launch returned 4 on Python socket denial. The full Linux workflow and stored CI artifact await independent confirmation under VL-004b.

## VL-013b · 2026-12-19
- Change — Added SARIF 2.1.0 export, bounded scope metadata and validated Kani locations with no source file reads.
- Test — `sh scripts/check.sh` and `target/debug/cargo-verilemma report --format sarif --store target/counter.z3RwO8at/store --run "$(awk '/^run /{print $2}' target/counter.z3RwO8at/fail)"`. Validated the pass and fail exports against the SchemaStore SARIF 2.1.0 schema with Ajv 6.12.6.
- Result — Both reports validated. The counterexample pointed to src/proofs.rs line 7. Unsafe locations failed without partial output. 77 Rust and 20 Python tests passed.
- Limits — Location extraction supports pinned Kani exports and portable relative Rust paths. Rendering does not evaluate policy.

## VL-018d · 2026-12-19
- Change — Enforced per-container deadlines, memory and swap limits, verified the cgroup settings at runtime and scheduled bounded batches in plan order. Updated the Linux example and reviewed manifest digest.
- Test — Ran both commands generated by `linux_worker.docker_args` for the feature workspace via `docker run --rm --platform linux/amd64` with `--limits 90 2048` passed to the launcher, then repeated demo-limits with `--limits 1 2048`. Ran `sh scripts/kani/test-workspace.sh` and `sh scripts/check.sh`.
- Result — Both concurrent Linux runs passed. The one-second run exited 124. The CLI regression mapped timeout to 3 and preserved record order. Both macOS profiles passed. 78 Rust and 22 Python tests passed.
- Limits — The Linux container commands ran directly. The CLI concurrency test used recorded exports and a stub worker. CI lifecycle confirmation remains open. Native workers reject explicit limits.

## VL-001e · 2026-12-19
- Change — Consolidated future milestones in the English README, removed the standalone plan and updated references, the architecture overview and the changelog.
- Test — Ran `sh scripts/check.sh`, `cargo build --locked -p cargo-verilemma`, the README planning and report commands, and `cargo run --offline` in a temporary consumer package. Scanned tracked files and resolved local Markdown links and anchors.
- Result — The quick start matched its documented output. The Rust example printed both harnesses. Text, JSON and SARIF rendered successfully. All 68 local links resolved. The workspace passed 78 Rust and 22 Python tests.
- Limits — The audit covers the current tracked tree. Historical commits are preserved. Licensing and public release approval remain separate decisions.

## VL-001f · 2026-12-19
- Change — Added the supplied Verilemma artwork, theme-aware README wordmark and a 1280 × 640 GitHub social preview.
- Test — Parsed the SVGs with Python ElementTree, checked PNG dimensions, rendered the preview with resvg and ran `sh scripts/check.sh`.
- Result — All three SVGs parsed. The avatar and social preview matched their expected dimensions. The workspace passed 78 Rust and 22 Python tests.
- Limits — GitHub profile and social preview settings are managed separately from Git.

## VL-004b · 2026-12-19
- Change — Recorded the successful Linux jobs and artifact inventory for dea6d18.
- Test — Reviewed GitHub Actions jobs 155908611243 and 155908611117, including their logs and artifact metadata and `sh scripts/check.sh`.
- Result — The workspace passed and the Linux sandbox ran both profiles, the positive harnesses and the negative control successfully.
- Limits — GitHub supplied the archive digests. No protected release decision was made.

## VL-016a · 2026-12-19
- Change — Added standalone framing harness and summary runner.
- Test — `python3 -B tests/fixtures/ocip/verify.py envelope::framing` and `sh scripts/check.sh`.
- Result — 207 passed, three unreachable library checks, six satisfied covers and zero failures. Repository checks passed.
- Limits — Apple Silicon, unwind 10, at most nine bytes.

## VL-016b · 2026-12-19
- Change — Compared the reducer with a widened state oracle and added a negative control.
- Test — `python3 -B tests/fixtures/ocip/verify.py session::transition`, `python3 -B tests/fixtures/ocip/reject_all.py` and `sh scripts/check.sh`.
- Result — 96 checks passed and five covers were satisfied. The mutant failed the named assertion. Repository checks passed.
- Limits — One transition from arbitrary state on Apple Silicon.

## VL-017a · 2026-12-19
- Change — Added isolated mutation trials for framing, counters, limits, phase and positive progress.
- Test — `python3 -B scripts/mutate-ocip.py` and `sh scripts/check.sh`.
- Result — The baseline passed and all 13 mutants failed their assigned test. Repository checks passed.
- Limits — Curated native mutations only.

## VL-017c · 2026-12-19
- Change — Added stateful byte decoding and compared both intermediate and final views.
- Test — `python3 -B tests/fixtures/ocip/verify.py envelope::incremental::splits`, `python3 -B tests/fixtures/ocip/verify.py envelope::framing` and `sh scripts/check.sh`.
- Result — 307 split checks passed, three internal checks unreachable, both covers satisfied. Framing and repository checks passed.
- Limits — Two feeds totaling up to nine bytes.

## VL-017d · 2026-12-19
- Change — Modeled completion, authorization, discard and duplicate suppression.
- Test — `python3 -B tests/fixtures/ocip/verify.py session::release::authorization`, `python3 -B tests/fixtures/ocip/verify.py session::transition` and `sh scripts/check.sh`.
- Result — 69 authorization checks passed and three covers satisfied. Session and repository checks passed.
- Limits — Single optional byte and synthetic boolean authorization.

## VL-019a · 2026-12-19
- Change — Created a separate optional workspace crate for exclusive, bounded scratch writes.
- Test — `cargo test --locked -p verilemma-assist` and `sh scripts/check.sh`.
- Result — Traversal, replacement, oversized input, cleanup and both link cases passed with repository checks.
- Limits — Trusted private temp root. Files are inert and never executed.

## VL-019b · 2026-12-19
- Change — Restricted proposals to five total byte operations and rendered fixed Rust from enum values.
- Test — `cargo test --locked -p verilemma-assist` and `sh scripts/check.sh`.
- Result — All 15 adversarial inputs rejected before writing. Existing path and repository tests passed.
- Limits — No arbitrary Rust support. Semantic correctness still needs independent checks.

## VL-020a · 2026-12-19
- Change — Added attempt, elapsed time and cumulative per-error limits with a scripted provider and controllable clock.
- Test — `cargo test --locked -p verilemma-assist` and `sh scripts/check.sh`.
- Result — Six assistance tests and repository checks passed, including late success rejection.
- Limits — Cooperative deadlines for trusted callbacks only.

## VL-020b · 2026-12-19
- Change — Reviewed widened byte tasks and added independent exhaustive reruns with mismatched negative controls.
- Test — `cargo run --locked -p verilemma-assist --example local -- --local` and `sh scripts/check.sh`.
- Result — Ten proposals rejected, five suggested, five negative controls detected and ten full-domain reruns passed. Repository checks passed.
- Limits — Enumerative local provider, synthetic tasks, same host. No external model or release approval.

## VL-017b · 2026-12-19
- Change — Added deterministic frame generation and replayed eight saved boundary inputs in normal checks.
- Test — `sh scripts/fuzz-ocip.sh 600`, `sh scripts/fuzz-ocip.sh 1` and `sh scripts/check.sh`.
- Result — 3,027,500,000 frames compared in 600.014420042 seconds without a mismatch. Replay and repository checks passed.
- Limits — Biased pseudo-random sampling through 69 bytes without coverage feedback. The ten-minute run used the same native parser before adding separate bounded harnesses.

## VL-023a · 2026-12-19
- Change — Added a separate read-only metadata collector with identity checks and diagnostic-only classification.
- Test — `python3 -B -m unittest discover -s scripts/ci` and `sh scripts/check.sh`.
- Result — Valid receipt accepted and 14 tamper cases rejected. Repository checks passed.
- Limits — Requires default branch adoption for live PR runs. No archive inspection, branch protection changes or merge authority.

## VL-023b · 2026-12-19
- Change — Rechecked both workspace harnesses in a fresh offline read-only Linux container.
- Test — `docker run --rm --platform linux/amd64 --network none --read-only --cap-drop ALL --security-opt no-new-privileges --memory 2048m --memory-swap 2048m --tmpfs /tmp:exec,size=1g -v "$PWD/examples/feature-workspace:/input:ro" -v "$PWD/scripts/kani/measure.py:/measure.py:ro" sha256:d53b5524997b8e4875d50781dd3b070ffe17b19ae589f866194a52b6f8b1c6db timeout 180 python3 -I /measure.py` and `sh scripts/check.sh`.
- Result — Cold runs took 2.814 and 2.325 seconds, warm runs 1.598 and 1.605. Peak RSS values recorded in ci.md. Repository checks passed.
- Limits — Emulated amd64, single samples, largest process RSS.

## VL-024b · 2026-12-19
- Change — Added a clean hosted Apple Silicon walkthrough and let both example scripts use the installed CLI.
- Test — `CARGO_NET_OFFLINE=true sh scripts/test-install.sh` and `sh scripts/check.sh`.
- Result — Local installation, arithmetic, counter, workspace and repository checks passed. Online installation could not resolve the index locally.
- Limits — Clean hosted result pending. Local run reused cached dependencies and pinned tools.

## VL-024a · 2026-12-19
- Change — Added CycloneDX inventory generation and documented registry and licensing observations.
- Test — `CARGO_NET_OFFLINE=true python3.11 scripts/release/inventory.py >target/sbom.json`, `python3.11 -B -m unittest discover -s scripts/release` and `sh scripts/check.sh`.
- Result — Two identical inventories with 74 components, 62 registry checksums and 12 missing workspace licenses. Registry lookups for both entry points returned 404. Repository checks passed.
- Limits — Blocked on a maintainer license decision, ownership and distribution review. No namespace reserved.

## VL-001c · 2026-12-19
- Change — Separated proposed verification, infrastructure and release responsibilities and review evidence.
- Test — `rg -n 'approval|owner' docs/engineering/release.md` and `sh scripts/check.sh`.
- Result — Reviewed ownership coverage and passed repository checks.
- Limits — Named reviewers and maintainer approval are outstanding. No repository settings changed.

## VL-024b · 2026-12-19
- Change — Recorded the clean hosted result for the published instructions.
- Test — `python3 -B scripts/kani/provision.py aarch64-apple-darwin target/kani-host`, `sh scripts/test-install.sh` and `sh scripts/check.sh`.
- Result — Job 155915800103 passed all three examples including negative controls. Repository checks passed.
- Limits — Source checkout installation on Apple Silicon only.

## VL-024c · 2026-12-19
- Change — Added OpenSSH checksum validation and documented outstanding alpha criteria.
- Test — `python3 -B -m unittest discover -s scripts/release` and `sh scripts/check.sh`.
- Result — Ephemeral signature accepted. Wrong signer, traversal, modified artifact and rewritten manifest rejected. All repository checks passed.
- Limits — Blocked on explicit approval, release identity, real signed artifacts and remaining readiness decisions. No tag or publication.

## VL-003a · 2026-12-19
- Change — Pinned Hax, Charon and Aeneas and retained LLBC and generated Lean identities.
- Test — `RUSTUP_HOME="$PWD/target/research/rustup" sh tests/research/extract.sh` and `sh scripts/check.sh`.
- Result — Produced both artifacts with the recorded digests and passed repository checks.
- Limits — Apple Silicon, default Rust sysroot, extraction only.

## VL-003b · 2026-12-19
- Change — Added the Fin 256 to Fin 65536 theorem and recorded Lean dependencies.
- Test — `target/research/lean-4.37.1-darwin_aarch64/bin/lean -o target/ByteSum.olean tests/research/ByteSum.lean` and `sh scripts/check.sh`.
- Result — Lean built exactSum with propext, Classical.choice and Quot.sound. Repository checks passed.
- Limits — Independent model, no Hax refinement proof.

## VL-021a · 2026-12-19
- Change — Bound source and generated outputs to the reviewed inventory.
- Test — `export RUSTUP_HOME="$PWD/target/research/rustup"; python3 -B tests/research/extraction.py "$(sh tests/research/extract.sh)"` and `sh scripts/check.sh`.
- Result — Fresh extraction matched 13 files. Missing, partial and linked outputs were rejected. Repository checks passed.
- Limits — Fixture-specific extraction status only.

## VL-021b · 2026-12-19
- Change — Pinned the standalone theorem source, built in a fresh directory and checked the exact dependency report.
- Test — `python3 -B tests/research/theorem.py` and `sh scripts/check.sh`.
- Result — Verilemma.exactSum compiled and all changed identity, placeholder and additional dependency cases were rejected. Repository checks passed.
- Limits — One reviewed theorem with trusted local Lean binaries.

## VL-022a · 2026-12-19
- Change — Checked separate Lean and Rust claims with matching byte domains and a maximum-pair cover.
- Test — `python3 -B tests/research/compare.py` and `sh scripts/check.sh`.
- Result — Lean audit passed and all four Kani checks including the cover succeeded. Repository checks passed.
- Limits — Independent representations with a reviewed manual mapping, no machine-checked refinement.

## VL-025a · 2026-12-19
- Change — Ran Verus on correct, incorrect and external-body fixtures with pinned positive identity.
- Test — `RUSTUP_HOME="$PWD/target/research/rustup" python3 -B tests/research/verus_probe.py` and `sh scripts/check.sh`.
- Result — One verified, one failed at line 5, and zero verified on the rejected bypass. Repository checks passed.
- Limits — Experimental fixture-specific classifier.

## VL-026a · 2026-12-19
- Change — Reviewed Creusot v0.16.0 package manifests and added normalized obligation reconciliation.
- Test — `python3 -B -m unittest discover -s tests/research` and `sh scripts/check.sh`.
- Result — Complete synthetic set accepted. Partial, duplicate, unknown, stale and failed sets rejected. Repository checks passed.
- Limits — No live solver integration, redistribution or legal determination.

## VL-027a · 2026-12-19
- Change — Checked the complete output digests and validated the local structured function entry.
- Test — `export RUSTUP_HOME="$PWD/target/research/rustup"; python3 -B tests/research/charon.py "$(sh tests/research/extract.sh)"` and `sh scripts/check.sh`.
- Result — Fresh export yielded byte_claim::sum. Eight changed or incomplete cases rejected. Repository checks passed.
- Limits — Pinned fixture and Charon version only.

## VL-024c · 2026-12-19
- Change — Updated milestones, tested platform scope and public reporting guidance.
- Test — `curl -sS https://api.github.com/repos/verilemma/verilemma/private-vulnerability-reporting` and `sh scripts/check.sh`.
- Result — GitHub returned enabled=false. Repository checks passed.
- Limits — No private contact was invented. Reporting setup, release artifacts and explicit approval remain outstanding.

## VL-024a · 2026-12-20
- Change — Adopted MIT at the project owner's request. Added LICENSE, Cargo declarations, a metadata regression test and updated release documentation. Reviewed the two license-only manifest diffs and refreshed the Kani fixture pins.
- Test — `CARGO_NET_OFFLINE=true python3.11 scripts/release/inventory.py >target/sbom.json`, `sh scripts/check.sh` and `export RUSTUP_HOME="$PWD/target/research/rustup"; python3 -B tests/research/charon.py "$(sh tests/research/extract.sh)"`.
- Result — All 17 first-party packages resolved to MIT. The regenerated inventory recorded MIT for all 12 workspace members. The extraction matched the reviewed fixture and repository checks passed.
- Limits — The project license is settled. VL-024a remains blocked on crate ownership and distribution review. Publishing stays disabled.

## VL-024d · 2026-12-20
- Change — Prepared 0.1.0-alpha.1 metadata, exact internal dependency versions, shared README and license files. Updated reviewed arithmetic manifest pins after inspecting the configuration changes.
- Test — `cargo metadata --offline --format-version 1` and `sh scripts/check.sh`.
- Result — The two public entry points resolve to ten candidates. All repository checks passed, including a new dependency graph regression test.
- Limits — Publishing remains disabled in the checkout. Archive verification and registry rehearsal are tracked in VL-024e.

## VL-024e · 2026-12-20
- Change — Added disposable staging, package content checks, an independent archive rebuild and a read-only hosted rehearsal workflow.
- Test — `python3 -B scripts/release/rehearse.py --offline` and `sh scripts/check.sh`.
- Result — All ten archives rebuilt from their packaged sources. The packaged CLI planned ADD-01 and ADD-02. Repository checks passed.
- Limits — Local registry DNS failed. Cargo offline temporary registry verification failed on a missing hash, so the independent build uses a temporary workspace with local patches. VL-024f records the separate hosted dry run.

## VL-024f · 2026-12-20
- Change — Separated the hosted Cargo dry run from archive generation for the independent rebuild.
- Test — `python3 -B scripts/release/rehearse.py` on job 155951098671, then `python3 -B scripts/release/rehearse.py --offline` and `sh scripts/check.sh` locally.
- Result — Cargo verified all ten candidates and skipped every upload. The subsequent archive lookup failed because publish did not leave the expected files. Explicit package generation and local checks passed after correction.
- Limits — The full corrected hosted job still needs confirmation.

## VL-024f · 2026-12-20
- Change — Recorded the successful clean Linux rehearsal and the ten-package order in the release knowledge base.
- Test — `python3 -B scripts/release/rehearse.py` on job 155951475671, `CARGO_NET_OFFLINE=true python3.11 scripts/release/inventory.py >target/sbom.json` and `sh scripts/check.sh`.
- Result — Ten Cargo verifications and ten skipped uploads. The archive rebuild passed, and the packaged CLI planned both arithmetic properties. The inventory listed 74 components including 12 local packages. Repository checks passed.
- Limits — No packages were published and no names were reserved. Real publication requires a separate review and approval.

## VL-024g · 2026-12-20
- Change — Drafted the first alpha release body with source installation, registry commands, tested scope and limitations.
- Test — `cargo build --offline --locked -p cargo-verilemma`, `target/debug/cargo-verilemma --version`, `target/debug/cargo-verilemma plan --profile ci --manifest-path examples/minimal-arithmetic/verilemma.toml --contracts examples/minimal-arithmetic/contracts.lock` and `sh scripts/check.sh`.
- Result — The CLI reported 0.1.0-alpha.1 and planned ADD-01 and ADD-02. Repository checks passed.
- Limits — Registry installation and tagged links require publication. No tag or public release was created.

## VL-024h · 2026-12-20
- Change — Added revision-bound source archive preparation, workspace inventory checks, independent package rehearsal and an unsigned checksum list. Documented first publication and partial upload handling.
- Test — `python3 -B -m unittest discover -s scripts/release` and `sh scripts/check.sh`.
- Result — Nine release tests passed including dirty checkout, revision mismatch and stale inventory rejection. Repository checks passed.
- Limits — Generated files are for review. Signing, registry upload, owner changes, tagging and release approval remain separate.

## VL-024i · 2026-12-20
- Change — Moved eight components into library modules, pinned the CLI to the library with opt-in execution and moved the fixed Kani decoder to a checkout example. Reviewed the root dependency substitutions and refreshed the arithmetic manifest digest. Kept source and harness digests unchanged.
- Test — `sh scripts/check.sh`, `CARGO_NET_OFFLINE=true sh scripts/test-install.sh`, `python3 -B scripts/release/rehearse.py --offline`.
- Result — 87 Rust and 39 Python tests passed, including independent core compilation and the library build without execution. The installed CLI passed both arithmetic checks, detected the intended counterexample, rejected stale evidence and passed both workspace profiles. Two unpacked archives rebuilt and planned both arithmetic obligations.
- Limits — Local Kani ran on Apple Silicon without Docker isolation. No registry uploads or changes to previously published components.

## VL-024j · 2026-12-20
- Change — Restricted staging to the two named candidates, validated archive targets and the exact CLI dependency, and added offline install and consumer checks. Updated the runbook to retire the previous batch.
- Test — `sh scripts/check.sh`, `python3 -B scripts/release/rehearse.py --offline`, `CARGO_NET_OFFLINE=true python3.11 -B scripts/release/inventory.py > target/two-package-sbom.json`.
- Result — 87 Rust and 40 Python tests passed. The installed CLI and the independent library consumer each planned two obligations from the packaged sources. Inventory validation accepted four workspace packages and 62 registry components.
- Limits — The rehearsal uses unpacked sources and cached dependencies. Registry installation, signing and publishing remain separate steps.

## VL-024k · 2026-12-20
- Change — Recorded publication of the two alpha packages, their ownership and checksums. Updated the quick start and release notes to use the exact registry versions.
- Test — In a temporary Cargo home with both downloaded crates and a cached index, ran `cargo install cargo-verilemma --version '=0.1.0-alpha.1' --locked --offline --root "$PWD"`, then `cargo verilemma plan --profile ci --manifest-path examples/minimal-arithmetic/verilemma.toml` from the repository root. Ran `cargo run --locked --offline --quiet` on the README consumer and `sh scripts/check.sh` in the checkout.
- Result — Both archive digests matched the registry and staged packages. Both commands selected ADD-01 and ADD-02. The consumer lockfile resolved the registry checksum without local patches. 87 Rust and 40 Python tests passed.
- Limits — Cargo used cached dependencies. No live solver, GitHub release, tag or signature was produced in this check.

## VL-001c · 2026-12-20
- Change — Recorded Ogün Kırıkçı’s approval of single-maintainer ownership for verification, infrastructure and releases. Documented the evidence required for self-review and changes to protected inputs.
- Test — `sh scripts/check.sh` and `python3 scripts/check_tasks.py`.
- Result — 87 Rust and 40 Python tests passed. The review procedure distinguishes maintainer decisions from automated results.
- Limits — No independent second reviewer was appointed. No repository permissions or protection rules changed.

## VL-024a · 2026-12-20
- Change — Completed the source distribution review for main at 3ac9bdf using the registry owner checks in VL-024k. Added an archive checker pinned to the release SBOM and crate digests.
- Test — `python3.11 -B scripts/release/audit_alpha.py target/alpha/3ac*/ target/alpha/live.3WgUyCmN ~/.cargo/registry/cache/index.crates.io-*` and `sh scripts/check.sh`.
- Result — All 62 cached dependency digests and the two published crates matched. Both license files matched the project MIT license. Reviewed all nine declared license expressions and recorded the additional Unicode notice. 87 Rust and 41 Python tests passed.
- Limits — Source distribution only. No external toolchain review, vulnerability scan or binary redistribution assessment.

## VL-024c · 2026-12-20
- Change — Recorded maintainer approval for the alpha, enabled private vulnerability reporting, updated the reporting instructions and saved a GitHub prerelease draft targeting main at 3ac9bdf.
- Test — `curl -sS -H 'Cache-Control: no-cache' 'https://api.github.com/repos/verilemma/verilemma/private-vulnerability-reporting?check=alpha1'`, `(cd target/alpha/3ac*/ && shasum -a 256 -c SHA256SUMS)` and `sh scripts/check.sh`.
- Result — The settings page and fresh API response confirmed reporting is enabled. All four artifact checksums, 87 Rust tests and 41 Python tests passed.
- Limits — Signing identity selection and a real detached signature are pending. The GitHub draft has no published tag or attached assets. Preserve the reviewed main revision until publication.

## VL-024c · 2026-12-20
- Change — With the maintainer’s approval, signed SHA256SUMS using the authorized Ed25519 key and published the [GitHub prerelease](https://github.com/verilemma/verilemma/releases/tag/v0.1.0-alpha.1). Verified the tag points to 3ac9bdf. Added the public signer record and verification instructions.
- Test — Downloaded the six assets into `target/alpha/github-verified`. Ran `python3 -B scripts/release/verify.py target/alpha/github-verified docs/releases/v0.1.0-alpha.1.allowed_signers ogunkirikci RELEASE.md REVISION verilemma-0.1.0-alpha.1.cdx.json verilemma-0.1.0-alpha.1.tar.gz`, `diff -qr target/alpha/github-verified target/alpha/3ac*/` and `sh scripts/check.sh`.
- Result — The public API confirmed a published prerelease. All six files matched locally. The detached signature and four checksums verified. Both crate archives and 62 dependency digests passed the repeat audit. 87 Rust and 41 Python tests passed.
- Limits — The signature authenticates the checksum list. It does not sign the Git tag or GitHub-generated archives. Platform and verification limits remain those of the public alpha.
