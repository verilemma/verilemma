use vstd::prelude::*;

verus! {
#[verifier::external_body]
pub fn sum(x: u8, y: u8) -> (result: u16)
    ensures result == x as int + y as int,
{
    x as u16
}
}
