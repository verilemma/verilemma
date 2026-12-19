#![forbid(unsafe_code)]
include!("helper.rs");

fn main() {
    let task = std::env::args().nth(1).unwrap();
    for x in 0..=u8::MAX {
        for y in 0..=u8::MAX {
            let a = u32::from(x);
            let b = u32::from(y);
            let expected = match task.as_str() {
                "sum" => a + b,
                "product" => a * b,
                "common" => a & b,
                "union" => a | b,
                "different" => a ^ b,
                _ => panic!("unknown task"),
            };
            assert_eq!(u32::from(hint(x, y)), expected, "{task} {x} {y}");
        }
    }
}
