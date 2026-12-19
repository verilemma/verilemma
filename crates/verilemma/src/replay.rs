use crate::{
    evidence::{Hash, Snapshot, Store},
    policy::{Rejection, Review},
};
use std::{fs, io, path::Path};

/// Independently reviewed configuration for a project rooted at its manifest directory.
pub struct Replay<'a> {
    pub manifest: &'a str,
    pub lock: &'a str,
    pub profile: &'a str,
    pub tools: &'a [(&'a str, &'a Path)],
}

#[derive(Debug, thiserror::Error)]
pub enum ReplayError {
    #[error("snapshot or evidence I/O failed: {0}")]
    Storage(#[from] io::Error),
    #[error("invalid replay configuration: {0}")]
    Configuration(String),
    #[error("replay requires a fresh nonempty run ID")]
    ReusedId,
    #[error("baseline rejected: {0:?}")]
    Baseline(Rejection),
    #[error("collection failed: {0}")]
    Collector(String),
    #[error("replay rejected: {0:?}")]
    Candidate(Rejection),
}

impl Replay<'_> {
    /// Review a trusted baseline, then require the same obligations on a fresh snapshot.
    /// The caller provides a unique run ID and a trusted collector that stores its own results.
    /// Keep the store outside the source tree. Mount the supplied path read-only in the worker.
    pub fn run(
        &self,
        root: &Path,
        store: &Store,
        baseline: Hash,
        fresh_id: &str,
        collect: impl FnOnce(&Path, &str) -> Result<Hash, String>,
    ) -> Result<Hash, ReplayError> {
        let previous = store.load(baseline)?;
        if fresh_id.trim().is_empty() || previous.run_id == fresh_id {
            return Err(ReplayError::ReusedId);
        }
        let snapshot = Snapshot::capture(root, self.manifest.as_bytes(), self.profile)?;
        let prepare = |id: &str| {
            Review::prepare(
                id,
                self.profile,
                snapshot.digest(),
                self.manifest,
                self.lock,
                self.tools.iter().copied(),
                |file| fs::read(snapshot.path().join(file)).map_err(|e| e.to_string()),
            )
            .map_err(ReplayError::Configuration)
        };
        prepare(&previous.run_id)?
            .evaluate(&previous)
            .map_err(ReplayError::Baseline)?;
        let digest = collect(snapshot.path(), fresh_id).map_err(ReplayError::Collector)?;
        snapshot.verify(self.manifest.as_bytes(), self.profile)?;
        let candidate = store.load(digest)?;
        previous
            .inputs
            .compare(&candidate.inputs)
            .map_err(|e| ReplayError::Candidate(Rejection::Inputs(e)))?;
        // Re-read tool identities after collection to detect changes during the run.
        prepare(fresh_id)?
            .evaluate(&candidate)
            .map_err(ReplayError::Candidate)?;
        Ok(digest)
    }
}
