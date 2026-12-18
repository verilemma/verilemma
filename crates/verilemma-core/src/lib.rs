//! Backend-independent declarations. A plan carries no verification result.
pub mod settings;
use settings::Settings;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug)]
pub struct Property {
    pub id: String,
    pub package: String,
    pub item: String,
    pub claim: String,
    pub entry: String,
    pub backend: Backend,
}

#[derive(Debug)]
pub enum Backend {
    Kani { unwind: u32 },
}

#[derive(Debug)]
pub struct Registry {
    settings: Settings,
    properties: BTreeMap<String, Property>,
    profiles: BTreeMap<String, BTreeSet<String>>,
}

fn identifier(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

fn rust_path(value: &str) -> bool {
    value.split("::").all(|part| {
        part.bytes()
            .next()
            .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
            && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    })
}

impl Registry {
    pub fn new(
        properties: Vec<Property>,
        profiles: BTreeMap<String, Vec<String>>,
    ) -> Result<Self, String> {
        Self::with_settings(properties, profiles, Settings::default())
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn with_settings(
        properties: Vec<Property>,
        profiles: BTreeMap<String, Vec<String>>,
        settings: Settings,
    ) -> Result<Self, String> {
        if let Some(workspace) = &settings.workspace {
            workspace.validate()?;
            for p in &properties {
                if !workspace.packages.contains(&p.package) {
                    return Err(format!("{}: package outside workspace selection", p.id));
                }
            }
        }
        if properties.is_empty() || profiles.is_empty() {
            return Err("at least one property and profile are required".into());
        }
        let mut index = BTreeMap::new();
        for property in properties {
            let id = &property.id;
            if !identifier(id)
                || !identifier(&property.package)
                || !rust_path(&property.item)
                || !rust_path(&property.entry)
                || property.claim.trim().is_empty()
                || property.claim.chars().any(char::is_control)
            {
                return Err(format!("invalid property declaration: {id:?}"));
            }
            if matches!(property.backend, Backend::Kani { unwind: 0 }) {
                return Err(format!("{id}: unwind must be positive"));
            }
            if index.contains_key(id) {
                return Err(format!("duplicate property: {id}"));
            }
            index.insert(id.clone(), property);
        }
        let mut requirements = BTreeMap::new();
        for (name, ids) in profiles {
            if !identifier(&name) || ids.is_empty() {
                return Err(format!("invalid or empty profile: {name:?}"));
            }
            let mut required = BTreeSet::new();
            for id in ids {
                if !index.contains_key(&id) {
                    return Err(format!("{name}: unknown property {id:?}"));
                }
                if !required.insert(id.clone()) {
                    return Err(format!("{name}: duplicate requirement {id}"));
                }
            }
            requirements.insert(name, required);
        }
        Ok(Self {
            settings,
            properties: index,
            profiles: requirements,
        })
    }

    pub fn properties(&self) -> impl Iterator<Item = &Property> {
        self.properties.values()
    }

    pub fn plan(&self, profile: &str) -> Result<impl Iterator<Item = &Property>, String> {
        let ids = self
            .profiles
            .get(profile)
            .ok_or_else(|| format!("unknown profile: {profile:?}"))?;
        Ok(ids.iter().map(|id| &self.properties[id]))
    }
}
