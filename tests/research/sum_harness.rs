#[kani::proof]
fn exact_sum() {
    let (x, y): (u8, u8) = kani::any();
    let actual = sum(x, y);
    kani::cover!(x == 255 && y == 255, "maximum pair");
    assert!(actual as u32 == x as u32 + y as u32, "exact widened sum");
}
