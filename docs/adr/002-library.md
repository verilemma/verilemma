# ADR 002 — Offer a single library entry point

Recorded 2026-12-19. Development API, subject to review.

Expose the existing domain, contract, backend, evidence and policy types through the verilemma crate. Consumers can share the same types with the CLI without parsing terminal output. Keep process execution, Docker, concrete solver adapters and CLI parsing outside this entry point. Keep OCIP under tests.

The library currently uses path dependencies. Its public API can evolve before publication. Adding a new backend still requires a reviewed declaration and interpretation of its evidence.
