# ADR 001 — Separate domain rules from input and process handling

Recorded 2026-12-19. Implemented for the planning prototype. Maintainer review remains open.

The planner must be testable without Cargo subprocesses, solver installations or filesystem fixtures at runtime. Keep registry invariants in a dependency-free core. Decode TOML in a separate configuration crate. Keep argument parsing and terminal output in the binary. Compile the arithmetic fixture independently.

This adds a conversion step but keeps serialization choices out of domain types. Introduce executor, adapter, evidence and policy crates as their first tested responsibilities arrive. Revisit the explicit backend enum when a second backend needs a different contract.
