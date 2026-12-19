# Hosted Linux validation

GitHub Actions reported successful checkout, execution and artifact upload for commit `dea6d18ff541ac7482c1262df0f5f177aa4278e36c223ebb9cc4632c6b039d96`. These historical results apply only to that revision.

| Job | Artifact ID | SHA-256 reported by GitHub |
| --- | --- | --- |
| [Workspace checks](https://github.com/verilemma/verilemma/actions/runs/50528231954/job/155908611243) | 17325807385 | `fe0a98ab913580d59e76e7cdcd32aaa1e6c2d17e472979acd88c1f1bc75c39c9` |
| [Kani sandbox](https://github.com/verilemma/verilemma/actions/runs/50528232021/job/155908611117) | 17325891833 | `720255c10b9c186ca8ef7442f5e41ddda16dfcaca5497427faad8115f90997f0` |

The workspace log includes 71 task records and 22 passing Python tests. The sandbox log shows successful exact_sum and overflow checks and a counterexample for negative_control. Check and gate each accepted two obligations for ci and one for quick. The workflow keeps artifacts for 14 days. These are job logs and provider-reported digests. They do not independently authenticate the runner or authorize a merge.
