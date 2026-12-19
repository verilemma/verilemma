mod common;
use common::{MANIFEST, observations};
use verilemma::backend::{Outcome, ProcessStatus};
use verilemma::evidence::{Hash, Inputs, Run, Store};
use verilemma::policy::{Rejection, Review};

const LOCK: &str = include_str!("../../../examples/minimal-arithmetic/contracts.lock");
const SOURCE: &[u8] = include_bytes!("../../../examples/minimal-arithmetic/src/verification.rs");

fn fixture() -> (Review, Run) {
    let tool = tempfile::NamedTempFile::new().unwrap();
    let tools = [("mock", tool.path())];
    let source = Hash::bytes(b"tree");
    let review = Review::prepare("fresh", "ci", source, MANIFEST, LOCK, tools, |_| {
        Ok(SOURCE.to_vec())
    })
    .unwrap();
    let inputs = Inputs::capture(source, MANIFEST.as_bytes(), LOCK.as_bytes(), tools).unwrap();
    (
        review,
        Run {
            run_id: "fresh".into(),
            profile: "ci".into(),
            inputs,
            records: observations(),
        },
    )
}

#[test]
fn reviews_a_complete_stored_fixture() {
    let (review, run) = fixture();
    let root = tempfile::tempdir().unwrap();
    let store = Store::open(root.path()).unwrap();
    store.put(b"mock").unwrap();
    store.put(b"").unwrap();
    let digest = store.save(&run).unwrap();
    assert_eq!(review.evaluate(&store.load(digest).unwrap()), Ok(()));
}

#[test]
fn rejects_replay_profile_changes_and_different_sources() {
    let (review, mut run) = fixture();
    run.run_id = "old".into();
    assert_eq!(review.evaluate(&run), Err(Rejection::StaleRun));
    run.run_id = "fresh".into();
    run.profile = "smoke".into();
    assert_eq!(review.evaluate(&run), Err(Rejection::WrongProfile));
    run.profile = "ci".into();
    let tool = tempfile::NamedTempFile::new().unwrap();
    run.inputs = Inputs::capture(
        Hash::bytes(b"new tree"),
        MANIFEST.as_bytes(),
        LOCK.as_bytes(),
        [("mock", tool.path())],
    )
    .unwrap();
    assert!(matches!(review.evaluate(&run), Err(Rejection::Inputs(_))));
}

#[test]
fn rejects_weaker_or_unchecked_bounds_and_assumptions() {
    let (review, mut run) = fixture();
    run.records[1].unwind = 0;
    assert_eq!(
        review.evaluate(&run),
        Err(Rejection::Bounds("ADD-02".into()))
    );
    run.records[1].unwind = 2;
    run.records[1].complete_unwinding = false;
    assert!(matches!(review.evaluate(&run), Err(Rejection::Bounds(_))));
    run.records[1].complete_unwinding = true;
    assert!(review.evaluate(&run).is_ok());
    run.records[1].assumptions.push("new restriction".into());
    assert!(matches!(
        review.evaluate(&run),
        Err(Rejection::Assumptions(_))
    ));
}

#[test]
fn rejects_vacuous_or_duplicated_coverage() {
    let (review, mut run) = fixture();
    let cover = run.records[0].covers[0].clone();
    for covers in [vec![], vec!["unrelated".into()], vec![cover.clone(), cover]] {
        run.records[0].covers = covers;
        assert_eq!(
            review.evaluate(&run),
            Err(Rejection::Coverage("ADD-01".into()))
        );
    }
}

#[test]
fn rejects_non_success_and_incomplete_results() {
    let (review, mut run) = fixture();
    for outcome in [
        Outcome::Unknown,
        Outcome::Unsupported,
        Outcome::Counterexample,
    ] {
        run.records[0].finding.outcome = outcome;
        assert!(matches!(review.evaluate(&run),Err(Rejection::Finding(_,v)) if v==outcome));
    }
    run.records[0].finding.outcome = Outcome::Passed;
    for status in [
        ProcessStatus::TimedOut,
        ProcessStatus::Exited(2),
        ProcessStatus::ResourceLimit,
    ] {
        run.records[0].status = status;
        assert!(matches!(review.evaluate(&run),Err(Rejection::Process(_,s)) if s==status));
    }
    run.records.pop();
    assert!(matches!(
        review.evaluate(&run),
        Err(Rejection::Obligations(_))
    ));
}

#[test]
fn rejects_missing_or_substituted_domains() {
    let (review, mut run) = fixture();
    for domain in [None, Some("only zero inputs".into())] {
        run.records[0].domain = domain;
        assert!(matches!(review.evaluate(&run), Err(Rejection::Bounds(_))));
    }
}
