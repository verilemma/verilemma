use verilemma::backend::{Finding, Outcome, ProcessStatus};
use verilemma::evidence::{Hash, Record};

pub const MANIFEST: &str = include_str!("../../../../examples/minimal-arithmetic/verilemma.toml");

pub fn observations() -> Vec<Record> {
    [
        (
            "ADD-01",
            "verification::exact_sum",
            "maximum representable sum",
        ),
        ("ADD-02", "verification::overflow", "overflow reachable"),
    ]
    .into_iter()
    .map(|(id, entry, cover)| Record {
        finding: Finding {
            property_id: id.into(),
            entry: entry.into(),
            outcome: Outcome::Passed,
        },
        status: ProcessStatus::Exited(0),
        domain: Some(
            if id == "ADD-01" {
                "a and b are u8, widened sum <= 255"
            } else {
                "a and b are u8, widened sum > 255"
            }
            .into(),
        ),
        unwind: 1,
        complete_unwinding: true,
        covers: vec![cover.into()],
        assumptions: vec![],
        stdout: Hash::bytes(b"mock"),
        stderr: Hash::bytes(b""),
    })
    .collect()
}
