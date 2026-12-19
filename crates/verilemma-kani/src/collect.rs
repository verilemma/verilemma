use crate::{Export, Obligation, Observation, Site};
use verilemma_backend::{Execution, Finding, Outcome, ProcessStatus};
use verilemma_config::contracts::Contract;
use verilemma_core::{Backend, Property};
use verilemma_evidence::{Hash, Record};

/// Normalize a single trusted invocation. The caller must enforce the selected
/// package, target, entry and unwind bound and retain both original streams.
pub fn collect(
    property: &Property,
    contract: &Contract,
    target: &str,
    execution: &Execution,
) -> Result<Record, String> {
    let sites = contract
        .kani
        .as_ref()
        .ok_or("missing reviewed Kani sites")?;
    let [cover] = contract.covers.as_slice() else {
        return Err("expected one reviewed cover".into());
    };
    let (crate_name, _) = property.item.split_once("::").ok_or("missing crate name")?;
    let expected = Obligation {
        target,
        crate_name,
        entry: &property.entry,
        file: &contract.source,
        assertion: Site {
            line: sites.assertion_line,
            description: &sites.assertion_description,
        },
        cover: Some(Site {
            line: sites.cover_line,
            description: cover,
        }),
    };
    let observation = match execution.status {
        ProcessStatus::Exited(code) => {
            Export::decode(&execution.stdout)?.observe(&expected, code)?
        }
        ProcessStatus::TimedOut
        | ProcessStatus::ResourceLimit
        | ProcessStatus::Terminated
        | ProcessStatus::Cancelled => Observation::Timeout,
        other => return Err(format!("worker error: {other:?}")),
    };
    let outcome = match observation {
        Observation::VerifiedWithinInvocation => Outcome::Passed,
        Observation::Counterexample => Outcome::Counterexample,
        _ => Outcome::Unknown,
    };
    let complete = matches!(
        observation,
        Observation::VerifiedWithinInvocation | Observation::Counterexample
    );
    let Backend::Kani { unwind } = property.backend;
    Ok(Record {
        status: execution.status,
        finding: Finding {
            property_id: property.id.clone(),
            entry: property.entry.clone(),
            outcome,
        },
        domain: Some(contract.domain.clone()),
        unwind,
        complete_unwinding: complete,
        covers: if complete {
            contract.covers.clone()
        } else {
            vec![]
        },
        assumptions: vec![],
        stdout: Hash::bytes(&execution.stdout),
        stderr: Hash::bytes(&execution.stderr),
    })
}
