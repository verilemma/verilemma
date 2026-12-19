//! A standalone consumer of the verification CLI.
pub fn advance(value: u8) -> u8 {
    value.saturating_add(1)
}

#[cfg(kani)]
mod proofs;
