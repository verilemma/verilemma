# Optional backend experiments

Run from the repository root with trusted local tools. No experiment contributes to a gate decision. Keep downloaded tools and generated outputs under target/research.

## Byte addition extraction

Install Rust nightly-2026-11-25 with Cargo and the normal Apple Silicon sysroot. Unpack the following archives into the indicated paths under target/research after checking SHA-256.

| Tool | Destination | Archive digest |
| --- | --- | --- |
| [cargo-hax 0.5.1](https://github.com/pereq-dev/hax/releases/download/cargo-hax-v0.5.1/cargo-hax-aarch64-apple-darwin.tar.zst) | . | `fd7716eb410bcdf67b63e54da6857ba523f303c26c5f8fa9f8dcf0c06f91f9f1` |
| [Charon](https://github.com/AeneasVerif/charon/releases/download/nightly-2026.12.03/charon-macos-aarch64.tar.gz) | charon | `ae8b099d091eb3bfc69ab6127eea24a8a43b896cc19b2ff98f297f8fb3be0fe1` |
| [Aeneas](https://github.com/pereq-dev/aeneas/releases/download/build-cfd79c8/aeneas-macos-aarch64.tar.gz) | aeneas | `e149e8095ef28d9cf9b5be30d37673302ab11bbe69c772fd9f9d350b16440e40` |

Run `sh tests/research/extract.sh`. The script uses local paths in a disposable copy of the pinned configuration and prints its directory. The default sysroot limits standard library MIR availability. The fixture only uses primitive casts and addition. The LLBC SHA-256 was `a9b416c10bca9079794060af106490eaf952505fa8b88f6cda97e338cf57c7aa`. The generated Funs.lean SHA-256 was `8ba5363a4126f54f1fd49bee8644c21d389558986bc9a993b4513952259a725f`. The generated project targets Lean 4.36.0. Extraction makes no claim about Lean elaboration.

## Standalone Lean model

Unpack [Lean 4.37.1](https://github.com/leanprover/lean4/releases/download/v4.37.1/lean-4.37.1-darwin_aarch64.tar.zst) under target/research after checking SHA-256 `0df6123af7fc756bd9f5688afebf700f1bf6412d997e581b27e341afb45c8a75`. Run `target/research/lean-4.37.1-darwin_aarch64/bin/lean -o target/ByteSum.olean tests/research/ByteSum.lean`. The model imports Init and checks that addition modulo 65536 is exact for two values below 256. Lean reported propext, Classical.choice and Quot.sound. This independent theorem uses a different toolchain from the generated Hax project and does not establish correctness of the translation.

Run `python3 -B tests/research/extraction.py "$(sh tests/research/extract.sh)"` to check the reviewed source and complete generated output inventory. The only positive status is extracted-only. Changes to the extractor require independent review of the generated files before updating the pins.

Run `python3 -B tests/research/theorem.py` for a fresh build of the reviewed theorem. The source digest fixes the type, body, imports and axiom query. The checker rejects any additional diagnostic or change to the exact dependency report. It assumes the trusted Lean distribution above.

Run `python3 -B tests/research/compare.py` with the pinned native Kani host and Lean installation. Both claims quantify over all 65,536 ordered byte pairs without assumptions. Lean compares the 16-bit modular result with natural addition. Kani checks the Rust u16 result against u32 addition and reaches (255, 255). The largest reference sum is 510, so the reference cannot wrap. Agreement relies on this manual domain mapping.

## Verus diagnostics

Use [Verus 0.2026.12.13.c2ee748](https://github.com/verus-lang/verus/releases/download/release/0.2026.12.13.c2ee748/verus-0.2026.12.13.c2ee748-arm64-macos.zip) with Rust 1.100.1 under target/research on Apple Silicon. Archive SHA-256 is `cd4dadc450ecead8bc9b52a7e14f8da43d9d38d4fc57f157a23fc06a08afa6e3`. Run `python3 -B tests/research/verus_probe.py`. Only the pinned positive fixture with one verified function can pass. The wrong implementation fails its postcondition at line 5. Its external_body variant exits successfully with zero verified functions and is rejected.

## Creusot and Why3 distribution review

At v0.16.0 the [Creusot](https://github.com/creusot-rs/creusot/blob/v0.16.0/creusot/Cargo.toml) and [creusot-std](https://github.com/creusot-rs/creusot/blob/v0.16.0/creusot-std/Cargo.toml) manifests declare LGPL-2.1-or-later. The [cargo-creusot manifest](https://github.com/creusot-rs/creusot/blob/v0.16.0/cargo-creusot/Cargo.toml) disables publishing. Upstream describes the [Coma and Why3 pipeline](https://github.com/creusot-rs/creusot/blob/v0.16.0/README.md).

Keep these tools external for this experiment. No Creusot crate, Why3 binary or solver is bundled. Before distributing any component, review its exact license, notices, source availability, modifications and linking arrangements with the release owner. Review prover terms separately.

`why3.py` exercises synthetic normalized records only. Supply a separate expected goal inventory. Every goal requires exactly one current Valid result. Missing, stale, repeated, unknown or extra results prevent completion. No raw session parser or live proof is implied.

## Charon inventory

Run `python3 -B tests/research/charon.py "$(sh tests/research/extract.sh)"`. The reviewed export uses Charon 0.1.333 (49d0b6ba812f1186843ac7a53be5ee30bf7d2d5d) and the Aeneas preset. The reader verifies the complete output digest inventory, then checks the sparse function table for the single error-free local function byte_claim::sum with a structured body at index 20. This fixture-specific index is not stable across crates or extractor versions.
