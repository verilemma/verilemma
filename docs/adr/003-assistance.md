# ADR 003 · Keep assistance outside verification

A proposal is untrusted data. Keep it in an optional workspace crate with no dependency from core, policy, CLI or the execution path. Give each attempt a fresh temporary directory and accept only the literal name `helper.rs`. Exclusive creation prevents replacing an existing entry. Discard the entire scratch object after any I/O failure.

The trusted host controls the temporary root and retains exclusive access to the directory. Never expose that directory to provider processes. This interface does not defend against a hostile process running as the same user. Staging alone does not permit execution. A proposal must receive independent review and verification before use.

For the first experiment accept exactly `x OP y` with one of +, *, &, | or ^. Render a fixed private function that widens both byte arguments before evaluation. Every expression terminates without overflow across the entire input domain. Keep expected values, assumptions, assertions and harness control flow outside the helper. Never use a hint to filter inputs or compute the expected answer. A syntactically safe hint can still be wrong.

The search loop limits total calls and counts each evaluation error code across attempts. Invalid syntax has its own error bucket. Elapsed time includes evaluation. Trusted local callbacks must return promptly because the loop rejects late answers but cannot interrupt a blocked callback. Suggested results carry no policy authority.

## Local evaluation

Run `cargo run --locked -p verilemma-assist --example local -- --local` in a trusted Unix checkout. The opt-in provider enumerates five expressions against two examples each. Review the tasks against the independent u32 oracle in examples/support/oracle.rs. Sum and product fit u16 at maxima 510 and 65025. The three bit operations preserve the eight-bit range. All byte pairs are in scope without assumptions.

| Task | Samples for (3,5) and (255,2) | Rejected candidates | Independent runs |
| --- | --- | --- | --- |
| Sum | 8, 257 | 0 | 2 passed |
| Product | 15, 510 | 1 | 2 passed |
| Common bits | 1, 2 | 2 | 2 passed |
| Union | 7, 255 | 3 | 2 passed |
| Different bits | 6, 253 | 4 | 2 passed |

Each generated helper was compiled outside the provider, failed a deliberately mismatched oracle and passed two fresh processes checking all 65,536 pairs each. The provider uses no language model. The tasks are synthetic and the same host and compiler are used throughout.
