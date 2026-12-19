# ADR 004 — Publish the library and Cargo subcommand

Recorded 2026-12-20. Supersedes the package boundaries in ADR 001 and ADR 002.

Users consume a library or install a Cargo command. Eight support packages had to move in lockstep and required separate registry uploads. Keep their responsibilities in modules of `verilemma`. Pin `cargo-verilemma` to the matching library prerelease. The experimental assistant and arithmetic target remain private.

Planning, report decoding and evidence review work without the `execution` feature. The CLI enables it for workspace discovery and bounded local execution. Worker selection, trust checks and presentation stay in the CLI. The fixed smoke decoder lives in a checkout-only example. OCIP stays under tests.

Module boundaries provide less compile-time isolation than separate packages. Compile core independently in the check suite and check the library without CLI features. Changes to public module paths now share one library version.
