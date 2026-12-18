//! Requested planning scope. Execution capabilities are checked separately.
use std::{collections::BTreeSet, num::NonZeroU32};

#[derive(Debug, Default)]
pub struct Settings {
    pub workspace: Option<Workspace>,
    pub kani: Option<Limits>,
}

#[derive(Debug)]
pub struct Workspace {
    pub packages: Vec<String>,
    pub target: String,
    pub features: Vec<String>,
    pub all_features: bool,
}

#[derive(Debug)]
pub struct Limits {
    pub timeout_secs: NonZeroU32,
    pub max_memory_mib: NonZeroU32,
    pub jobs: NonZeroU32,
}

impl Workspace {
    pub(super) fn validate(&self) -> Result<(), String> {
        let valid = |name: &str| super::identifier(name) && !name.starts_with('-');
        let distinct =
            |names: &[String]| names.iter().collect::<BTreeSet<_>>().len() == names.len();
        if self.packages.is_empty()
            || !distinct(&self.packages)
            || !self.packages.iter().all(|s| valid(s))
        {
            return Err("workspace.packages requires distinct package names".into());
        }
        if self.target.split('-').count() < 3
            || !self.target.split('-').all(|part| {
                !part.is_empty()
                    && part
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.'))
                    && part.as_bytes()[0].is_ascii_alphanumeric()
            })
        {
            return Err("invalid workspace.target triple".into());
        }
        if self.all_features && !self.features.is_empty() {
            return Err("all_features conflicts with explicit features".into());
        }
        if !distinct(&self.features) || !self.features.iter().all(|s| valid(s)) {
            return Err("invalid or duplicate workspace feature".into());
        }
        Ok(())
    }
}
