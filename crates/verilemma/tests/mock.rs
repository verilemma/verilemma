use verilemma::backend::*;
use verilemma::core::{Backend as Kind, Property};

fn property() -> Property {
    Property {
        id: "ADD-01".into(),
        package: "example".into(),
        item: "example::add".into(),
        entry: "proof::add".into(),
        claim: "Exact sum".into(),
        backend: Kind::Kani { unwind: 1 },
    }
}

struct Mock;
impl Backend for Mock {
    fn plan(&self, property: &Property) -> Result<Invocation, String> {
        if property.id.is_empty() {
            return Err("missing id".into());
        }
        Ok(Invocation {
            executable: "mock".into(),
            args: vec![property.entry.clone().into()],
        })
    }
    fn collect(&self, execution: &Execution) -> Result<Finding, String> {
        assert!(matches!(execution.status, ProcessStatus::Exited(_)));
        let mut report = Finding {
            property_id: property().id,
            entry: property().entry,
            outcome: Outcome::Passed,
        };
        match execution.stdout.as_slice() {
            b"ok" => {}
            b"wrong-id" => report.property_id = "ADD-02".into(),
            b"wrong-entry" => report.entry = "proof::other".into(),
            b"fail" => report.outcome = Outcome::Counterexample,
            b"unknown" => report.outcome = Outcome::Unknown,
            b"unsupported" => report.outcome = Outcome::Unsupported,
            _ => return Err("invalid output".into()),
        }
        Ok(report)
    }
}

struct Stub(ProcessStatus, &'static [u8]);
impl Executor for Stub {
    fn execute(&self, invocation: &Invocation) -> Execution {
        assert_eq!(invocation.args, ["proof::add"]);
        Execution {
            status: self.0,
            stdout: self.1.into(),
            stderr: vec![],
        }
    }
}

#[test]
fn successful_exit_requires_a_matching_positive_report() {
    let run = |bytes| assess(&property(), &Mock, &Stub(ProcessStatus::Exited(0), bytes));
    assert_eq!(run(b"ok").decision, Decision::EligibleForReview);
    for bytes in [
        b"".as_slice(),
        b"fail",
        b"unsupported",
        b"unknown",
        b"wrong-id",
        b"wrong-entry",
    ] {
        assert!(matches!(run(bytes).decision, Decision::Blocked(_)));
    }
}

#[test]
fn preserve_counterexamples_and_block_conflicting_exit_codes() {
    let run = |bytes| assess(&property(), &Mock, &Stub(ProcessStatus::Exited(1), bytes));
    let failed = run(b"fail");
    assert_eq!(failed.finding.unwrap().outcome, Outcome::Counterexample);
    assert_eq!(failed.execution.unwrap().status, ProcessStatus::Exited(1));
    assert_eq!(
        failed.decision,
        Decision::Blocked(BlockReason::Outcome(Outcome::Counterexample))
    );
    assert_eq!(
        run(b"ok").decision,
        Decision::Blocked(BlockReason::NonzeroExit(1))
    );
}

#[test]
fn never_decode_partial_output() {
    use ProcessStatus::*;
    for status in [TimedOut, Cancelled, ResourceLimit, SpawnFailed, Terminated] {
        let result = assess(&property(), &Mock, &Stub(status, b"ok"));
        assert_eq!(result.decision, Decision::Blocked(BlockReason::Interrupted));
        assert!(result.finding.is_none());
        assert_eq!(result.execution.unwrap().status, status);
    }
}

#[test]
fn planning_failure_has_no_execution() {
    let mut p = property();
    p.id.clear();
    let result = assess(&p, &Mock, &Stub(ProcessStatus::Exited(0), b"ok"));
    assert!(result.execution.is_none());
    assert!(matches!(
        result.decision,
        Decision::Blocked(BlockReason::Planning(_))
    ));
}
