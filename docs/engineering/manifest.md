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

All fields are required. Unknown fields fail decoding. The CLI validates even unselected profiles. The plan defaults to ci. A plan cannot establish that a symbol exists, that the harness proves the claim or that an unwind limit suffices. The broader RFC schema remains under development.

## Starting a project

Run `cargo verilemma init` to create the [starter manifest](../../crates/cargo-verilemma/templates/verilemma.toml). The destination directory must exist. The command creates the file exclusively and returns code 4 if the destination already exists. It never merges or rewrites declarations. Replace the example property and bounds manually.
