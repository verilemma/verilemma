//! Strict TOML boundary for the experimental planning schema.
pub mod contracts;
mod settings;

use serde::Deserialize;
use std::collections::BTreeMap;
use verilemma_core::{Backend, Property, Registry};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid TOML manifest: {0}")]
    Decode(#[from] toml::de::Error),
    #[error("unsupported schema_version: {0}")]
    Version(u32),
    #[error("{0}")]
    Invalid(String),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    workspace: Option<settings::WorkspaceInput>,
    backends: Option<settings::Backends>,
    schema_version: u32,
    profiles: BTreeMap<String, Profile>,
    properties: Vec<Declaration>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    require: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Declaration {
    id: String,
    package: String,
    item: String,
    claim: String,
    entry: String,
    backend: BackendName,
    bounds: Bounds,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum BackendName {
    Kani,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Bounds {
    unwind: u32,
}

pub fn parse(input: &str) -> Result<Registry, Error> {
    let manifest: Manifest = toml::from_str(input)?;
    if manifest.schema_version != 1 {
        return Err(Error::Version(manifest.schema_version));
    }
    let profiles = manifest
        .profiles
        .into_iter()
        .map(|(name, p)| (name, p.require))
        .collect();
    let properties = manifest
        .properties
        .into_iter()
        .map(|p| Property {
            id: p.id,
            package: p.package,
            item: p.item,
            claim: p.claim,
            entry: p.entry,
            backend: match p.backend {
                BackendName::Kani => Backend::Kani {
                    unwind: p.bounds.unwind,
                },
            },
        })
        .collect();
    Registry::with_settings(
        properties,
        profiles,
        settings::decode(manifest.workspace, manifest.backends),
    )
    .map_err(Error::Invalid)
}
