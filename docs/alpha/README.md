# Verilemma

Verilemma helps Rust developers plan bounded verification, run Kani and review evidence against declared properties. This package is part of the 0.1.0-alpha.1 preview. APIs and evidence formats may change.

Use the **verilemma** library for planning and review, or **cargo-verilemma** for the Cargo subcommand. The CLI enables the library’s optional `execution` feature for workspace discovery and process execution. See the [project walkthrough](https://github.com/verilemma/verilemma/tree/dev#quick-start) for examples.

Planning requires no solver. Live verification needs a trusted project and separately provisioned tools. The CLI targets Unix. The kani-smoke experiment requires a CLI built from the trusted source checkout and its companion scripts. Registry packages do not bundle those scripts, Kani or a solver.

A successful run applies only to the selected properties, domain and bounds. See the [trust model](https://github.com/verilemma/verilemma/blob/dev/docs/engineering/architecture.md) before running code.

Licensed under MIT.
