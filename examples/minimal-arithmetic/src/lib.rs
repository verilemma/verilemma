//! Small fixture with a widened reference calculation.
pub fn add(a: u8, b: u8) -> Option<u8> {
    a.checked_add(b)
}

#[cfg(kani)]
mod verification;

#[test]
fn all_byte_pairs_match_widened_reference() {
    for a in 0..=u8::MAX {
        for b in 0..=u8::MAX {
            assert_eq!(add(a, b), u8::try_from(u16::from(a) + u16::from(b)).ok());
        }
    }
}
