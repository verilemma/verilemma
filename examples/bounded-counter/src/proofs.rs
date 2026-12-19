use super::advance;

#[kani::proof]
fn monotone() {
    let value: u8 = kani::any();
    kani::cover!(value == u8::MAX, "maximum input reachable");
    assert!(advance(value) >= value);
}
