# OCIP test fixture

This directory is reserved for synthetic protocol regression cases. OCIP is a test suite only. It is outside the shipped CLI, backend, policy and workspace libraries. No production decoder, network service or customer payload belongs here.

The planned tests exercise framing boundaries, sequence and offset updates, pending byte limits and terminal transitions. Keep any reference implementation under this directory. Passing this suite cannot certify an external OCIP implementation. The first Kani and sandbox checks use the independent arithmetic fixture and do not depend on this suite.

## Fixture expectations

These choices define test data only. They are not normative OCIP requirements.

| Property | Expected behavior |
| --- | --- |
| P01 | A complete frame consumes exactly five header bytes plus the declared payload within the cap. |
| P02 | Short headers or valid headers with incomplete bodies require more input. |
| P03 | Flag zero returns the original payload and trailing suffix. This fixture rejects compression and other flags. |
| P04 | Read a four-byte unsigned big-endian length. Reject an over-limit value before requesting the body. |
| P05 | An active session accepts only the next sequence number and byte offset. Overflow rejects the event. |
| P06 | Ended, completed, aborted and failed phases reject input. Every rejection preserves state. |
| P08 | Pending bytes may reach the configured cap exactly. A larger total or oversized chunk is rejected. |
| P10–P13 | Valid chunks must succeed. Increase sequence by one and both offset and pending count by the chunk length. |

Fixture counters start at zero. Zero-length chunks are allowed and consume one sequence number. The session model covers only a single input transition. HTTP/2, protobuf, decompression, production buffering and real authorization are outside this fixture. Native tests are not Kani proofs.

Run `sh scripts/test-ocip.sh` from the repository root. The script checks formatting, compiles a standalone Rust test binary and runs the cases. The framing comparison covers all 256 flag values, ten declared lengths, six caps and nine input prefixes, for 138,240 combinations.

Session tests check progression across an empty chunk, duplicates and gaps, each terminal phase and both limits. A separate widened arithmetic calculation checks acceptance and state preservation for 256 counter and length combinations near zero and the u64 maximum.

## Bounded observations

Run `python3 -B tests/fixtures/ocip/verify.py envelope::framing` on Apple Silicon with the pinned host tools in `target/kani-host`. Inputs range from zero through nine bytes with arbitrary flags, lengths and u32 caps. The reference uses widened arithmetic. The maximum length cases check header decisions without allocating a maximum body.

The runner writes raw JSON under target and prints a summary for review against evidence/. Timestamps affect raw digests. Library-internal unreachable checks are counted separately. The named claim must succeed and each named cover must be satisfied. These local research runs do not enter the production gate.

Run `python3 -B tests/fixtures/ocip/verify.py session::transition` to compare one arbitrary transition with u128 arithmetic across all five phases. Run `python3 -B tests/fixtures/ocip/reject_all.py` for the negative control. It requires the specific transition assertion to fail.

Run `python3 -B scripts/mutate-ocip.py` for a clean baseline followed by 13 separately compiled defects. CASES maps each edit to a property and exact rejecting test. Compilation errors and missing tests do not count as detections.

P07 compares a byte-wise decoder with one-shot parsing after each of two feeds, including empty feeds. Run `python3 -B tests/fixtures/ocip/verify.py envelope::incremental::splits` for all splits of arbitrary inputs up to nine bytes. The decoder has space for four body and suffix bytes combined.

P09 models one buffered byte. Only completed, authorized output can be taken, once. Abort and failure discard it. Other denials preserve it. Run `python3 -B tests/fixtures/ocip/verify.py session::release::authorization`. The authorization input is a boolean supplied by the test.

## Differential fuzz smoke

Run `sh scripts/fuzz-ocip.sh 600` for ten minutes of deterministic pseudo-random generation (initial state 0xd1b54a32d192ed03). Frames contain zero through 69 bytes with biased lengths and caps. This compares the one-shot parser to the independent decoder without coverage feedback. On a mismatch, save the decimal cap and bytes as a space-separated line in regressions.txt. The normal suite replays the eight seeded cases.
