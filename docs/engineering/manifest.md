# Planning manifest v1

Use the [complete example](../../examples/minimal-arithmetic/verilemma.toml). By default the CLI reads verilemma.toml in the current directory. There is no parent directory discovery.

| Field | Rule |
| --- | --- |
| schema_version | Integer 1 |
| profiles.NAME.require | Nonempty array of distinct declared IDs |
| properties | Nonempty array of tables with unique IDs |
| id, package, profile name | Nonempty ASCII letters, digits, underscores or hyphens |
| item, entry | Simple Rust paths with ASCII identifier segments separated by double colons |
| claim | Nonblank text without control characters |
| backend | kani |
| bounds.unwind | Positive u32, a requested limit only |

All fields are required. Unknown fields fail decoding. The CLI validates even unselected profiles. The plan defaults to ci. A plan cannot establish that a symbol exists, that the harness proves the claim or that an unwind limit suffices. See the [milestones](../../README.md#milestones) for planned work.

## Starting a project

Run `cargo verilemma init` to create the [starter manifest](../../crates/cargo-verilemma/templates/verilemma.toml). The destination directory must exist. The command creates the file exclusively and returns code 4 if the destination already exists. It never merges or rewrites declarations. Replace the example property and bounds manually.

## Comparing declared contracts

Run from the repository root.

```sh
cargo verilemma plan --manifest-path examples/minimal-arithmetic/verilemma.toml --contracts examples/minimal-arithmetic/contracts.lock
```

The optional [v1 contract lock](../../examples/minimal-arithmetic/contracts.lock) records the SHA-256 of the exact manifest bytes and one table per property. Each table names a harness file relative to the manifest directory, its SHA-256, the reviewed assertion, the input domain and distinct required cover labels. Hash the reviewed bytes using `shasum -a 256 FILE`. Changes to formatting also require review. All entries must match before any profile is printed.

The lock is the trust input. Supply it from an independently reviewed location in automation. An editable example lock demonstrates the format only. A match detects file changes but does not validate the reviewer's description, transitive dependencies, Rust symbol resolution or actual reachability. Verification still requires backend evidence.

## Optional workspace and resource settings

Version 1 accepts either or both tables below. Omitting them leaves the corresponding settings unspecified. The planner displays requested settings without resolving Cargo metadata or enforcing execution budgets.

```toml
[workspace]
packages = ["minimal-arithmetic"]
target = "x86_64-unknown-linux-gnu"
features = []
all_features = false

[backends.kani]
timeout_secs = 180
max_memory_mib = 2048
jobs = 2
```

Packages must be distinct and include every property package. The target requires at least three hyphen-separated components. Only syntax is checked. Features default to an empty list and all_features defaults to false. Explicit features must be unique and cannot be combined with all_features enabled. Names use ASCII letters, digits, underscores and hyphens without a leading hyphen. All three Kani limits are required together and accept positive 32-bit unsigned integers.

See [Linux resource limits](check.md#linux-resource-limits) for execution ranges and concurrency.

## Cargo target discovery

Pass `--cargo-manifest-path Cargo.toml` to `plan` on Unix for a trusted workspace. This runs `cargo metadata --format-version=1 --no-deps --frozen` with a 30-second timeout and 16 MiB shared output budget. Cargo metadata is optional and can be combined with contract comparisons.

Every package in the workspace selection must be a member and support each requested feature. For selected properties, the first segment of the item must match exactly one library or binary target after converting hyphens to underscores. Integration tests, examples and build scripts cannot satisfy a target. Ambiguity blocks the plan before any output. Resolution stops at the crate root.
