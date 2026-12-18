use serde::Deserialize;
use std::num::NonZeroU32;
use verilemma_core::settings::{Limits, Settings, Workspace};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct WorkspaceInput {
    packages: Vec<String>,
    target: String,
    #[serde(default)]
    features: Vec<String>,
    #[serde(default)]
    all_features: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Backends {
    kani: Kani,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Kani {
    timeout_secs: NonZeroU32,
    max_memory_mib: NonZeroU32,
    jobs: NonZeroU32,
}

pub(super) fn decode(workspace: Option<WorkspaceInput>, backends: Option<Backends>) -> Settings {
    Settings {
        workspace: workspace.map(|w| Workspace {
            packages: w.packages,
            target: w.target,
            features: w.features,
            all_features: w.all_features,
        }),
        kani: backends.map(|b| Limits {
            timeout_secs: b.kani.timeout_secs,
            max_memory_mib: b.kani.max_memory_mib,
            jobs: b.kani.jobs,
        }),
    }
}
