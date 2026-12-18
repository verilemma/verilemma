# Verilemma

Verilemma is a Cargo tool for planning Rust verification work. The current build validates declarations, lists claims and resolves profiles. It does **not** execute Kani or make merge decisions.

## Run the first example

Use rustup and Python 3.9 or newer. Run from the repository root in a POSIX shell. The workspace pins the Rust toolchain.

```sh
sh scripts/check.sh
cargo build --locked -p cargo-verilemma
export PATH="$PWD/target/debug:$PATH"
cargo verilemma list --properties --manifest-path examples/minimal-arithmetic/verilemma.toml
cargo verilemma plan --profile ci --manifest-path examples/minimal-arithmetic/verilemma.toml
```

Expect ADD-01 and ADD-02 in that order. Select the smoke profile for ADD-01 alone. Configuration errors exit with code 4. A successful plan only means the declarations were resolved.

## Engineering

Start with the [knowledge base](docs/engineering/README.md), [task ledger](docs/tasks/README.md) and [development journal](docs/tasks/journal.md).
