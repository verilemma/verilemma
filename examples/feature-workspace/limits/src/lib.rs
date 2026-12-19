pub fn cap(value: u8) -> u8 {
    value.min(100)
}

#[cfg(all(kani, feature = "proofs"))]
mod proofs;
