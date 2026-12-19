use serde_json::{Value, json};
use verilemma::kani::Export;

const SAMPLE: &[u8] = include_bytes!("../../../tests/fixtures/kani/0.68.0/exact_sum.stdout");

#[test]
fn decodes_captured_reports_including_failures() {
    for case in [
        "exact_sum",
        "overflow",
        "negative_control",
        "insufficient_unwind",
        "unreachable_cover",
        "timeout",
    ] {
        let file = format!("../../tests/fixtures/kani/0.68.0/{case}.stdout");
        Export::decode(&std::fs::read(file).unwrap()).unwrap_or_else(|e| panic!("{case}: {e}"));
    }
}

#[test]
fn rejects_truncated_unknown_and_inconsistent_exports() {
    assert!(Export::decode(&SAMPLE[..SAMPLE.len() - 1]).is_err());
    for (key, replacement) in [
        ("/metadata/version", json!("2.0")),
        ("/tools/kani", json!("0.67.0")),
        ("/error_details/0/has_errors", json!(true)),
        ("/cbmc/0/harness_id", json!("other")),
        ("/verification_results/summary/executed", json!(0)),
        ("/verification_results/results/0/checks/1/id", json!(1)),
        (
            "/verification_results/results/0/checks/0/status",
            json!("Ignored"),
        ),
        ("/verification_results/results/0/checks", json!([])),
        ("/property_details/0/property_details/passed", json!(12)),
    ] {
        let mut data: Value = serde_json::from_slice(SAMPLE).unwrap();
        *data.pointer_mut(key).unwrap() = replacement;
        assert!(
            Export::decode(&serde_json::to_vec(&data).unwrap()).is_err(),
            "{key}"
        );
    }
}
