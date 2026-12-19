use verilemma::backend::{Execution, Outcome, ProcessStatus};
use verilemma::config::contracts::check;
use verilemma::kani::collect;

const MANIFEST: &str = include_str!("../../../examples/minimal-arithmetic/verilemma.toml");
const LOCK: &str = include_str!("../../../examples/minimal-arithmetic/contracts.lock");
const SOURCE: &[u8] = include_bytes!("../../../examples/minimal-arithmetic/src/verification.rs");
const TARGET: &str = "aarch64-apple-darwin";

#[test]
fn requires_reviewed_sites_and_matching_export() {
    let (registry, mut contracts) = check(MANIFEST, LOCK, |_| Ok(SOURCE.to_vec())).unwrap();
    let p = registry.plan("ci").unwrap().next().unwrap();
    let c = contracts.get_mut(&p.id).unwrap();
    let mut execution = Execution {
        status: ProcessStatus::Exited(0),
        stdout: include_bytes!("../../../tests/fixtures/kani/0.68.0/exact_sum.stdout").to_vec(),
        stderr: vec![],
    };
    let r = collect(p, c, TARGET, &execution).unwrap();
    assert_eq!(r.finding.outcome, Outcome::Passed);
    assert_eq!(r.covers, c.covers);
    assert!(collect(p, c, "x86_64-unknown-linux-gnu", &execution).is_err());
    c.kani.as_mut().unwrap().assertion_line += 1;
    assert!(collect(p, c, TARGET, &execution).is_err());
    execution.status = ProcessStatus::TimedOut;
    let r = collect(p, c, TARGET, &execution).unwrap();
    assert_eq!(r.finding.outcome, Outcome::Unknown);
    assert!(!r.complete_unwinding && r.covers.is_empty());
    c.kani = None;
    assert!(collect(p, c, TARGET, &execution).is_err());
}

#[test]
fn rejects_invalid_site_metadata() {
    for bad in [
        LOCK.replace("cover_line = 8", "cover_line = 0"),
        LOCK.replace("assertion_line = 9", "assertion_line = 0"),
        LOCK.replace("assertion_description", "typo"),
    ] {
        assert!(check(MANIFEST, &bad, |_| Ok(SOURCE.to_vec())).is_err());
    }
}
