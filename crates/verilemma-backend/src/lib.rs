//! Interfaces between trusted adapters, process execution and evidence collection.
//! No subprocess is launched by this crate.
use std::{ffi::OsString, path::PathBuf};
use verilemma_core::Property;

#[derive(Debug)]
pub struct Invocation {
    pub executable: PathBuf,
    pub args: Vec<OsString>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProcessStatus {
    Exited(i32),
    SpawnFailed,
    Terminated,
    TimedOut,
    Cancelled,
    ResourceLimit,
    StreamError,
    CleanupFailed,
}

#[derive(Debug)]
pub struct Execution {
    pub status: ProcessStatus,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Passed,
    Counterexample,
    Unknown,
    Unsupported,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    pub property_id: String,
    pub entry: String,
    pub outcome: Outcome,
}

pub trait Backend {
    fn plan(&self, property: &Property) -> Result<Invocation, String>;
    /// Decode a complete execution, including nonzero exits with diagnostic evidence.
    fn collect(&self, execution: &Execution) -> Result<Finding, String>;
}

pub trait Executor {
    fn execute(&self, invocation: &Invocation) -> Execution;
}

#[derive(Debug, PartialEq, Eq)]
pub enum BlockReason {
    Planning(String),
    Interrupted,
    InvalidReport(String),
    WrongObligation,
    NonzeroExit(i32),
    Outcome(Outcome),
}

/// Eligibility only admits a finding to subsequent evidence checks.
/// No variant authorizes a merge.
#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    EligibleForReview,
    Blocked(BlockReason),
}

#[derive(Debug)]
pub struct Assessment {
    pub execution: Option<Execution>,
    pub finding: Option<Finding>,
    pub decision: Decision,
}

pub fn assess(property: &Property, backend: &dyn Backend, executor: &dyn Executor) -> Assessment {
    let invocation = match backend.plan(property) {
        Ok(plan) => plan,
        Err(error) => {
            return Assessment {
                execution: None,
                finding: None,
                decision: Decision::Blocked(BlockReason::Planning(error)),
            };
        }
    };
    let execution = executor.execute(&invocation);
    let mut finding = None;
    let decision = match execution.status {
        ProcessStatus::Exited(code) => match backend.collect(&execution) {
            Err(error) => Decision::Blocked(BlockReason::InvalidReport(error)),
            Ok(report) => {
                let decision =
                    if report.property_id != property.id || report.entry != property.entry {
                        Decision::Blocked(BlockReason::WrongObligation)
                    } else if report.outcome != Outcome::Passed {
                        Decision::Blocked(BlockReason::Outcome(report.outcome))
                    } else if code != 0 {
                        Decision::Blocked(BlockReason::NonzeroExit(code))
                    } else {
                        Decision::EligibleForReview
                    };
                finding = Some(report);
                decision
            }
        },
        _ => Decision::Blocked(BlockReason::Interrupted),
    };
    Assessment {
        execution: Some(execution),
        finding,
        decision,
    }
}
