# Hosted Linux validation

GitHub Actions reported successful checkout, execution and artifact upload for commit `dea6d18ff541ac7482c1262df0f5f177aa4278e36c223ebb9cc4632c6b039d96`. These historical results apply only to that revision.

| Job | Artifact ID | SHA-256 reported by GitHub |
| --- | --- | --- |
| [Workspace checks](https://github.com/verilemma/verilemma/actions/runs/50528231954/job/155908611243) | 17325807385 | `fe0a98ab913580d59e76e7cdcd32aaa1e6c2d17e472979acd88c1f1bc75c39c9` |
| [Kani sandbox](https://github.com/verilemma/verilemma/actions/runs/50528232021/job/155908611117) | 17325891833 | `720255c10b9c186ca8ef7442f5e41ddda16dfcaca5497427faad8115f90997f0` |

The workspace log includes 71 task records and 22 passing Python tests. The sandbox log shows successful exact_sum and overflow checks and a counterexample for negative_control. Check and gate each accepted two obligations for ci and one for quick. The workflow keeps artifacts for 14 days. These are job logs and provider-reported digests. They do not independently authenticate the runner or authorize a merge.

## PR diagnostics

The PR job runs candidate code with read-only permissions. Treat every byte of its log as untrusted. The separate workflow_run collector runs the default branch revision on a fresh runner. It reads GitHub metadata only, with no candidate checkout, shared cache, archive download or extraction. It records the PR head, run ID and platform digest for one first-attempt artifact. A rerun requires separate review because the listing can contain old artifacts.

A receipt can identify a forged log just as easily as a genuine one. It never satisfies a verification obligation or approves a merge. The default branch must first receive the workflow through review. Repository administrators control branch protection. Push-only Kani smoke checks remain separate.

## Cold and warm Kani recheck

On 2026-12-19 a fresh x86-64 Linux container ran the feature workspace at revision 278138f under Docker on Apple Silicon. With the recorded local image available, run from the repository root:

```sh
docker run --rm --platform linux/amd64 --network none --read-only --cap-drop ALL --security-opt no-new-privileges --memory 2048m --memory-swap 2048m --tmpfs /tmp:exec,size=1g -v "$PWD/examples/feature-workspace:/input:ro" -v "$PWD/scripts/kani/measure.py:/measure.py:ro" sha256:d53b5524997b8e4875d50781dd3b070ffe17b19ae589f866194a52b6f8b1c6db timeout 180 python3 -I /measure.py
```

| Harness | Cold seconds | Cold peak KiB | Warm seconds | Warm peak KiB |
| --- | ---: | ---: | ---: | ---: |
| demo-counter | 2.814 | 164980 | 1.598 | 36544 |
| demo-limits | 2.325 | 166148 | 1.605 | 36544 |

Both passes checked successful harness identity and a satisfied cover. Cold starts with an empty Cargo target for the workspace. Warm reuses build outputs inside that same container. The clock covers each cargo kani invocation including compilation. Linux wait4 reports peak RSS of the largest process in the reaped tree. This excludes container startup and does not measure aggregate concurrent memory. These are single sequential samples under emulation.

## Clean source installation

[GitHub job 155915800103](https://github.com/verilemma/verilemma/actions/runs/50530533475/job/155915800103) ran the README instructions on a fresh macOS 15 arm64 worker at `08b6748346b7d81c471d959bcd67eae490ac3740f6d5b9edf9419f5c10d1a793`. The log confirms installation of cargo-verilemma 0.1.0-dev, the expected arithmetic counterexample, rejection of stale counter evidence, the counter mutant and both workspace profiles through check and gate.
