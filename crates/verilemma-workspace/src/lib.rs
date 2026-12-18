//! Resolve declared Rust crate roots against Cargo workspace members.
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
use verilemma_core::{Property, Registry};

#[derive(Deserialize)]
struct Metadata {
    version: u32,
    workspace_members: Vec<String>,
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    id: String,
    features: BTreeMap<String, Vec<String>>,
    targets: Vec<Target>,
}

#[derive(Debug, Deserialize)]
pub struct Target {
    pub name: String,
    pub kind: Vec<String>,
    pub src_path: PathBuf,
}

impl Metadata {
    fn member(&self, name: &str) -> Result<&Package, String> {
        let mut candidates = self
            .packages
            .iter()
            .filter(|p| p.name == name && self.workspace_members.contains(&p.id));
        let package = candidates
            .next()
            .ok_or_else(|| format!("{name}: missing Cargo workspace member"))?;
        if candidates.next().is_some() {
            return Err(format!("{name}: ambiguous workspace member"));
        }
        Ok(package)
    }

    fn target(&self, p: &Property) -> Result<&Target, String> {
        let package = self.member(&p.package)?;
        let (root, _) = p
            .item
            .split_once("::")
            .ok_or_else(|| format!("{}: expected crate-qualified item", p.id))?;
        let mut candidates = package.targets.iter().filter(|t| {
            t.name.replace('-', "_") == root
                && t.kind.iter().any(|k| {
                    matches!(
                        k.as_str(),
                        "lib" | "rlib" | "bin" | "cdylib" | "staticlib" | "dylib"
                    )
                })
        });
        let target = candidates
            .next()
            .ok_or_else(|| format!("{}: no Cargo target for {root}", p.id))?;
        if candidates.next().is_some() {
            return Err(format!("{}: ambiguous Cargo target for {root}", p.id));
        }
        Ok(target)
    }
}

#[derive(Debug)]
pub struct ResolvedTarget {
    pub name: String,
    pub source: PathBuf,
}

fn resolve(
    bytes: &[u8],
    registry: &Registry,
    profile: &str,
) -> Result<BTreeMap<String, ResolvedTarget>, String> {
    let metadata: Metadata =
        serde_json::from_slice(bytes).map_err(|e| format!("invalid Cargo metadata: {e}"))?;
    if metadata.version != 1 {
        return Err("unsupported Cargo metadata version".into());
    }
    if let Some(scope) = &registry.settings().workspace {
        for name in &scope.packages {
            let package = metadata.member(name)?;
            for feature in &scope.features {
                if !package.features.contains_key(feature) {
                    return Err(format!("{name}: unknown Cargo feature {feature}"));
                }
            }
        }
    }
    registry
        .plan(profile)?
        .map(|p| {
            let target = metadata.target(p)?;
            Ok((
                p.id.clone(),
                ResolvedTarget {
                    name: target.name.clone(),
                    source: target.src_path.clone(),
                },
            ))
        })
        .collect()
}

#[cfg(unix)]
pub fn discover(
    path: &Path,
    registry: &Registry,
    profile: &str,
) -> Result<BTreeMap<String, ResolvedTarget>, String> {
    use verilemma_backend::{Executor, Invocation, ProcessStatus};
    use verilemma_executor::LocalExecutor;
    let path = path
        .canonicalize()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let invocation = Invocation {
        executable: std::env::var_os("CARGO")
            .unwrap_or_else(|| "cargo".into())
            .into(),
        args: vec![
            "metadata".into(),
            "--format-version=1".into(),
            "--no-deps".into(),
            "--frozen".into(),
            "--manifest-path".into(),
            path.into_os_string(),
        ],
    };
    let result = LocalExecutor::new(std::time::Duration::from_secs(30), 16 * 1024 * 1024)
        .execute(&invocation);
    if result.status != ProcessStatus::Exited(0) {
        return Err(format!(
            "cargo metadata failed ({:?}): {}",
            result.status,
            String::from_utf8_lossy(&result.stderr)
                .lines()
                .next()
                .unwrap_or_default()
        ));
    }
    resolve(&result.stdout, registry, profile)
}

#[cfg(not(unix))]
pub fn discover(
    _: &Path,
    _: &Registry,
    _: &str,
) -> Result<BTreeMap<String, ResolvedTarget>, String> {
    Err("Cargo discovery requires a Unix executor".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use verilemma_core::{
        Backend,
        settings::{Settings, Workspace},
    };

    fn registry() -> Registry {
        Registry::with_settings(
            vec![Property {
                id: "A".into(),
                package: "my-crate".into(),
                item: "my_crate::add".into(),
                claim: "Exact".into(),
                entry: "proof::add".into(),
                backend: Backend::Kani { unwind: 1 },
            }],
            BTreeMap::from([("ci".into(), vec!["A".into()])]),
            Settings {
                workspace: Some(Workspace {
                    packages: vec!["my-crate".into()],
                    target: "x86_64-unknown-linux-gnu".into(),
                    features: vec!["checked".into()],
                    all_features: false,
                }),
                kani: None,
            },
        )
        .unwrap()
    }

    fn metadata() -> serde_json::Value {
        json!({"version":1,"workspace_members":["a"],
            "packages":[{"name":"my-crate","id":"a","features":{"checked":[]},
                "targets":[{"name":"my_crate","kind":["lib"],"src_path":"/src/lib.rs"},
                           {"name":"my-crate","kind":["test"],"src_path":"/tests/mod.rs"}]}]})
    }

    #[test]
    fn ignores_test_targets_and_nonmembers() {
        let mut data = metadata();
        let mut other = data["packages"][0].clone();
        other["id"] = json!("dependency");
        data["packages"].as_array_mut().unwrap().push(other);
        let selected = resolve(data.to_string().as_bytes(), &registry(), "ci").unwrap();
        assert_eq!(selected["A"].source, Path::new("/src/lib.rs"));
    }

    #[test]
    fn rejects_ambiguity_after_crate_name_normalization() {
        let mut data = metadata();
        data["packages"][0]["targets"][1]["kind"] = json!(["bin"]);
        let error = resolve(data.to_string().as_bytes(), &registry(), "ci").unwrap_err();
        assert!(error.contains("ambiguous Cargo target"));
    }

    #[test]
    fn missing_features_members_and_targets_fail_closed() {
        for (key, value) in [
            ("/version", json!(2)),
            ("/workspace_members", json!([])),
            ("/packages/0/features", json!({})),
            ("/packages/0/targets", json!([])),
        ] {
            let mut data = metadata();
            *data.pointer_mut(key).unwrap() = value;
            assert!(
                resolve(data.to_string().as_bytes(), &registry(), "ci").is_err(),
                "{key}"
            );
        }
        assert!(resolve(b"{", &registry(), "ci").is_err());
    }
}
