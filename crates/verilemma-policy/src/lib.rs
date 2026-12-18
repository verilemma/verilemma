//! Compare observations with independently selected obligations.
use std::collections::BTreeMap;
use verilemma_core::{Property, Registry};
use verilemma_evidence::Record;

#[derive(Debug, PartialEq, Eq)]
pub enum Mismatch {
    InvalidProfile(String),
    Unexpected(String),
    Duplicate(String),
    WrongHarness(String),
    Missing(Vec<String>),
}

/// A structural match alone says nothing about the truth of a claim.
#[derive(Debug)]
pub struct Matched<'a> {
    pub property: &'a Property,
    pub record: &'a Record,
}

/// Select the profile from trusted policy, never from the report.
pub fn reconcile<'a>(
    registry: &'a Registry,
    profile: &str,
    records: &'a [Record],
) -> Result<Vec<Matched<'a>>, Mismatch> {
    let mut expected: BTreeMap<_, _> = registry
        .plan(profile)
        .map_err(Mismatch::InvalidProfile)?
        .map(|p| (p.id.as_str(), p))
        .collect();
    let mut matched = BTreeMap::new();
    for record in records {
        let id = &record.finding.property_id;
        if matched.contains_key(id) {
            return Err(Mismatch::Duplicate(id.clone()));
        }
        let property = expected
            .remove(id.as_str())
            .ok_or_else(|| Mismatch::Unexpected(id.clone()))?;
        if record.finding.entry != property.entry {
            return Err(Mismatch::WrongHarness(id.clone()));
        }
        matched.insert(id, Matched { property, record });
    }
    if !expected.is_empty() {
        return Err(Mismatch::Missing(
            expected.into_keys().map(str::to_owned).collect(),
        ));
    }
    Ok(matched.into_values().collect())
}

mod review;
pub use review::{Rejection, Review};
