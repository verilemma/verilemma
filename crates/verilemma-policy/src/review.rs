use crate::{Mismatch, reconcile};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use verilemma_backend::{Outcome, ProcessStatus};
use verilemma_config::contracts::{self, Contract};
use verilemma_core::{Backend, Registry};
use verilemma_evidence::{Hash, Inputs, Run};

#[derive(Debug, PartialEq, Eq)]
pub enum Rejection {
    StaleRun,
    WrongProfile,
    Inputs(String),
    Obligations(Mismatch),
    Process(String, ProcessStatus),
    Finding(String, Outcome),
    Bounds(String),
    Assumptions(String),
    Coverage(String),
}

/// All fields originate outside the candidate evidence.
pub struct Review {
    run_id: String,
    profile: String,
    expected: Inputs,
    registry: Registry,
    contracts: BTreeMap<String, Contract>,
}

impl Review {
    /// The coordinator supplies a fresh run ID, protected inputs and required tool inventory.
    pub fn prepare<'a>(
        run_id: &str,
        profile: &str,
        source: Hash,
        manifest: &str,
        lock: &str,
        tools: impl IntoIterator<Item = (&'a str, &'a Path)>,
        read: impl FnMut(&Path) -> Result<Vec<u8>, String>,
    ) -> Result<Self, String> {
        if run_id.trim().is_empty() {
            return Err("missing trusted run ID".into());
        }
        let (registry, contracts) = contracts::check(manifest, lock, read)?;
        let _ = registry.plan(profile)?;
        let expected = Inputs::capture(source, manifest.as_bytes(), lock.as_bytes(), tools)
            .map_err(|e| e.to_string())?;
        Ok(Self {
            run_id: run_id.into(),
            profile: profile.into(),
            registry,
            contracts,
            expected,
        })
    }

    /// Evaluate normalized, independently authenticated observations.
    /// This cannot authenticate the collector or establish solver correctness.
    pub fn evaluate(&self, run: &Run) -> Result<(), Rejection> {
        if run.run_id != self.run_id {
            return Err(Rejection::StaleRun);
        }
        if run.profile != self.profile {
            return Err(Rejection::WrongProfile);
        }
        self.expected
            .compare(&run.inputs)
            .map_err(Rejection::Inputs)?;
        let matched = reconcile(&self.registry, &self.profile, &run.records)
            .map_err(Rejection::Obligations)?;
        for pair in matched {
            let id = &pair.property.id;
            let r = pair.record;
            if r.status != ProcessStatus::Exited(0) {
                return Err(Rejection::Process(id.clone(), r.status));
            }
            if r.finding.outcome != Outcome::Passed {
                return Err(Rejection::Finding(id.clone(), r.finding.outcome));
            }
            let Backend::Kani { unwind } = pair.property.backend;
            if r.domain.as_deref() != Some(self.contracts[id].domain.as_str())
                || !r.complete_unwinding
                || r.unwind < unwind
            {
                return Err(Rejection::Bounds(id.clone()));
            }
            // Version 1 has no approved extra assumptions.
            if !r.assumptions.is_empty() {
                return Err(Rejection::Assumptions(id.clone()));
            }
            let expected = &self.contracts[id].covers;
            let actual: BTreeSet<_> = r.covers.iter().collect();
            if actual.len() != r.covers.len() || actual != expected.iter().collect() {
                return Err(Rejection::Coverage(id.clone()));
            }
        }
        Ok(())
    }
}
