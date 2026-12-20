# Changelog

## Unreleased

## 0.1.0-alpha.1 — 2026-12-20

Published `verilemma` and `cargo-verilemma` on crates.io and [signed source artifacts on GitHub](https://github.com/verilemma/verilemma/releases/tag/v0.1.0-alpha.1). See the [release notes](docs/releases/v0.1.0-alpha.1.md) and [registry verification](docs/engineering/release.md#registry-verification).

### Changed

- Consolidate eight support crates into modules of `verilemma`. The CLI enables the optional `execution` feature (VL-024i).

### Added

- Prepare the library, CLI and their internal crates for a 0.1.0-alpha.1 packaging rehearsal (VL-024d).

- Adopt the MIT License for Verilemma and declare it in Cargo metadata (VL-024a).

- Reproduce an isolated source installation and run three native examples on Apple Silicon (VL-024b).

- Enforce Linux Kani timeout, memory and job budgets with ordered evidence collection (VL-018d).

- Export bounded findings and validated source locations with `report --format sarif` (VL-013b).

- Bind Linux workspace checks to a Docker image digest and retain both profile runs in the smoke workflow (VL-018c).

- Run reviewed Cargo workspace members with named features or all features through check and gate (VL-006c).

- Run the standalone bounded counter example with the native macOS worker and identify failed assertions in CLI diagnostics (VL-009f).

- Execute and recheck reviewed obligations with `check` and `gate` using a pinned external worker (VL-009d).

- Bind project-specific Kani reports to reviewed assertion and cover sites (VL-008c).

- Replay a stored baseline through a caller-supplied collector on a fresh source snapshot with `verilemma::Replay` (VL-012b).

- Embed planning, evidence and policy APIs through the local `verilemma` Rust crate (VL-001d).

- Run the fixed Kani experiment with `cargo verilemma kani-smoke` through Docker or an explicitly selected native macOS toolchain (VL-009e).

- Block unreviewed arithmetic source or Cargo configuration changes before Kani execution (VL-006b).

- Pin Kani 0.68.0 toolchains, validate arithmetic reports in Rust and exercise six real macOS exports (VL-002b–d, VL-008a–b).

- Add an experimental Linux Kani smoke workflow with sandbox probes and a negative control. Validated isolation, resource limits and arithmetic on Docker Desktop using linux/amd64 (VL-018a–b).

- Inspect stored observations, bounds and assumptions with `report --format text` or `report --format json` (VL-013a).

- Fingerprint local sources and planning settings with `cargo verilemma fingerprint` (VL-010a).

- Diagnose missing Kani installations and mismatched versions with `doctor` (VL-009b).

- Resolve workspace members, crate targets and declared feature names with `plan --cargo-manifest-path` (VL-006a).

- Validate workspace scope and display requested Kani resource limits in plans (VL-005d).

- Compare plans with a separate contract lock using `plan --contracts PATH` (VL-005c).

- Create a starter manifest with `cargo verilemma init` without overwriting local edits (VL-009c).

- List declared properties and plan verification by profile in stable ID order (VL-009a).
- Validate the experimental TOML planning schema and reject missing or duplicate requirements (VL-005a, VL-005b).
- Explore checked byte addition with the minimal arithmetic example (VL-002a).

### Changed

- Consolidate the project milestones and example walkthroughs in the [README](README.md#milestones) (VL-001e).

### Current limitations

Kani is the only supported backend. Native runs require trusted code. The local gate depends on independently trusted inputs and collection. Protected CI and public releases remain under development.
