use super::cap;

#[kani::proof]
fn upper_bound() {
    let value: u8 = kani::any();
    kani::cover!(value > 100, "above limit reachable");
    assert!(cap(value) <= 100);
}
