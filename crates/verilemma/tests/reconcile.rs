mod common;
use common::{MANIFEST, observations};
use verilemma::policy::{Mismatch, reconcile};

#[test]
fn restores_stable_order() {
    let registry = verilemma::config::parse(MANIFEST).unwrap();
    let mut records = observations();
    records.reverse();
    let paired = reconcile(&registry, "ci", &records).unwrap();
    assert_eq!(paired[0].property.id, "ADD-01");
    assert_eq!(paired[1].record.finding.property_id, "ADD-02");
}

#[test]
fn refuses_empty_missing_extra_and_duplicate_observations() {
    let registry = verilemma::config::parse(MANIFEST).unwrap();
    let mut records = observations();
    assert_eq!(
        reconcile(&registry, "ci", &[]).unwrap_err(),
        Mismatch::Missing(vec!["ADD-01".into(), "ADD-02".into()])
    );
    assert_eq!(
        reconcile(&registry, "ci", &records[..1]).unwrap_err(),
        Mismatch::Missing(vec!["ADD-02".into()])
    );
    assert_eq!(
        reconcile(&registry, "smoke", &records).unwrap_err(),
        Mismatch::Unexpected("ADD-02".into())
    );
    records[1] = records[0].clone();
    assert_eq!(
        reconcile(&registry, "ci", &records).unwrap_err(),
        Mismatch::Duplicate("ADD-01".into())
    );
}

#[test]
fn rejects_harness_substitution_and_unknown_profile() {
    let registry = verilemma::config::parse(MANIFEST).unwrap();
    let mut records = observations();
    records[0].finding.entry = records[1].finding.entry.clone();
    assert_eq!(
        reconcile(&registry, "ci", &records).unwrap_err(),
        Mismatch::WrongHarness("ADD-01".into())
    );
    assert!(matches!(
        reconcile(&registry, "absent", &records),
        Err(Mismatch::InvalidProfile(_))
    ));
}
