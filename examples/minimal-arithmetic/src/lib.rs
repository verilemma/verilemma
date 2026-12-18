//! Small fixture with a widened reference calculation.
pub fn add(a: u8, b: u8) -> Option<u8> {
    a.checked_add(b)
}

#[cfg(kani)]
mod verification {
    use super::add;

    #[kani::proof]
    fn exact_sum() {
        let (a, b): (u8, u8) = kani::any();
        let sum = u16::from(a) + u16::from(b);
        if sum <= 255 {
            kani::cover!(sum == 255, "maximum representable sum");
            assert_eq!(add(a, b).map(u16::from), Some(sum));
        }
    }

    #[kani::proof]
    fn overflow() {
        let (a, b): (u8, u8) = kani::any();
        if u16::from(a) + u16::from(b) > 255 {
            kani::cover!(true, "overflow reachable");
            assert_eq!(add(a, b), None);
        }
    }
}

#[test]
fn all_byte_pairs_match_widened_reference() {
    for a in 0..=u8::MAX {
        for b in 0..=u8::MAX {
            assert_eq!(add(a, b), u8::try_from(u16::from(a) + u16::from(b)).ok());
        }
    }
}
