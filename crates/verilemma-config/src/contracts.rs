//! Compare a candidate plan with an independently supplied contract snapshot.
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Component, Path},
};
use verilemma_core::Registry;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    schema_version: u32,
    manifest_sha256: String,
    contracts: BTreeMap<String, Contract>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contract {
    pub assertion: String,
    pub domain: String,
    pub covers: Vec<String>,
    pub kani: Option<KaniSites>,
    pub source: String,
    source_sha256: String,
}

/// Reviewed locations for the single-cover Kani adapter.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KaniSites {
    pub assertion_line: u32,
    pub assertion_description: String,
    pub cover_line: u32,
}

fn valid_label(s: &str) -> bool {
    !s.trim().is_empty() && !s.chars().any(char::is_control)
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// The caller supplies a trusted lock and a source reader rooted at the manifest.
/// Exact file matching detects edits but cannot establish program semantics.
pub fn check(
    manifest: &str,
    lock: &str,
    mut read: impl FnMut(&Path) -> Result<Vec<u8>, String>,
) -> Result<(Registry, BTreeMap<String, Contract>), String> {
    let snapshot: Snapshot =
        toml::from_str(lock).map_err(|e| format!("invalid contract lock: {e}"))?;
    if snapshot.schema_version != 1 {
        return Err("unsupported contract lock version".into());
    }
    if snapshot.manifest_sha256 != digest(manifest.as_bytes()) {
        return Err("manifest differs from contract lock".into());
    }
    let registry = super::parse(manifest).map_err(|e| e.to_string())?;
    if registry.properties().count() != snapshot.contracts.len() {
        return Err("contract set differs from declared properties".into());
    }
    let mut sources = BTreeMap::new();
    for property in registry.properties() {
        let id = &property.id;
        let contract = snapshot
            .contracts
            .get(id)
            .ok_or_else(|| format!("{id}: missing contract"))?;
        let mut covers = BTreeSet::new();
        if !valid_label(&contract.assertion)
            || !valid_label(&contract.domain)
            || contract.covers.is_empty()
            || !contract
                .covers
                .iter()
                .all(|s| valid_label(s) && covers.insert(s))
        {
            return Err(format!(
                "{id}: invalid assertion, domain or required covers"
            ));
        }
        let path = Path::new(&contract.source);
        if path.as_os_str().is_empty()
            || !path.components().all(|c| matches!(c, Component::Normal(_)))
        {
            return Err(format!("{id}: invalid harness path"));
        }
        if let Some(sites) = &contract.kani
            && (sites.assertion_line == 0
                || sites.cover_line == 0
                || !valid_label(&sites.assertion_description)
                || contract.covers.len() != 1)
        {
            return Err(format!("{id}: invalid Kani sites"));
        }
        let hash = match sources.entry(path) {
            std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::btree_map::Entry::Vacant(e) => e.insert(digest(&read(path)?)),
        };
        if *hash != contract.source_sha256 {
            return Err(format!("{id}: harness differs from contract lock"));
        }
    }
    Ok((registry, snapshot.contracts))
}
