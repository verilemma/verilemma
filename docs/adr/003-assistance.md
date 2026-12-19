# ADR 003 · Keep assistance outside verification

A proposal is untrusted data. Keep it in an optional workspace crate with no dependency from core, policy, CLI or the execution path. Give each attempt a fresh temporary directory and accept only the literal name `helper.rs`. Exclusive creation prevents replacing an existing entry. Discard the entire scratch object after any I/O failure.

The trusted host controls the temporary root and retains exclusive access to the directory. Never expose that directory to provider processes. This interface does not defend against a hostile process running as the same user. Staging alone does not permit execution. A proposal must receive independent review and verification before use.

For the first experiment accept exactly `x OP y` with one of +, *, &, | or ^. Render a fixed private function that widens both byte arguments before evaluation. Every expression terminates without overflow across the entire input domain. Keep expected values, assumptions, assertions and harness control flow outside the helper. Never use a hint to filter inputs or compute the expected answer. A syntactically safe hint can still be wrong.

The search loop limits total calls and counts each evaluation error code across attempts. Invalid syntax has its own error bucket. Elapsed time includes evaluation. Trusted local callbacks must return promptly because the loop rejects late answers but cannot interrupt a blocked callback. Suggested results carry no policy authority.
