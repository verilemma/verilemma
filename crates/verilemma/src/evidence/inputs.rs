use super::Hash;
use std::{collections::BTreeMap, io, path::Path};

/// Captured identities are compared against a separately trusted baseline.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inputs {
    source: Hash,
    policy: Hash,
    specification: Hash,
    tools: BTreeMap<String, Hash>,
}

impl Inputs {
    pub fn capture<'a>(
        source: Hash,
        policy: &[u8],
        specification: &[u8],
        binaries: impl IntoIterator<Item = (&'a str, &'a Path)>,
    ) -> io::Result<Self> {
        let mut tools = BTreeMap::new();
        for (role, path) in binaries {
            if role.trim().is_empty()
                || role.chars().any(char::is_control)
                || tools.contains_key(role)
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "invalid or duplicate tool role",
                ));
            }
            tools.insert(role.to_owned(), Hash::file(path)?);
        }
        if tools.is_empty() || policy.is_empty() || specification.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "missing tool, policy or specification",
            ));
        }
        Ok(Self {
            source,
            policy: Hash::bytes(policy),
            specification: Hash::bytes(specification),
            tools,
        })
    }

    pub fn compare(&self, observed: &Self) -> Result<(), String> {
        if self.source != observed.source {
            return Err("source fingerprint mismatch".into());
        }
        if self.policy != observed.policy {
            return Err("policy digest mismatch".into());
        }
        if self.specification != observed.specification {
            return Err("specification digest mismatch".into());
        }
        if self.tools.is_empty() || self.tools.keys().ne(observed.tools.keys()) {
            return Err("tool inventory mismatch".into());
        }
        for (role, digest) in &self.tools {
            if observed.tools[role] != *digest {
                return Err(format!("tool digest mismatch: {role}"));
            }
        }
        Ok(())
    }
}
