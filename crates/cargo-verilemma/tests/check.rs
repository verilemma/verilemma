#![cfg(unix)]
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
};
use verilemma_backend::Outcome;
use verilemma_evidence::{Hash, Store};

struct Project {
    dir: tempfile::TempDir,
    worker: PathBuf,
    pin: String,
}
impl Project {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let worker = dir.path().join("worker");
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap();
        let project = dir.path().join("project");
        fs::create_dir_all(project.join("src")).unwrap();
        for file in ["verilemma.toml", "contracts.lock", "src/verification.rs"] {
            fs::copy(
                root.join("examples/minimal-arithmetic").join(file),
                project.join(file),
            )
            .unwrap();
        }
        fs::write(&worker,r#"#!/bin/sh
set -eu
if [ "$MODE" = workspace ]; then
  test "$1" = --workspace-v2
  test "$2" = proofs,extra
  shift 2
fi
test -f "$1/src/verification.rs"
test "$2" = minimal-arithmetic
test "$4" = 1
test "$5" = aarch64-apple-darwin
case "$MODE" in
  never) exit 7 ;;
  mutate) touch "$1/modified" ;;
  invalid) echo "broken"; exit 0 ;;
  timeout) if [ "$3" = verification::overflow ]; then cat "$FIXTURES/timeout.stdout"; exit 1; fi ;;
  counterexample) if [ "$3" = verification::exact_sum ]; then cat counterexample.json; exit 1; fi ;;
  failure) sed 's/verification::negative_control/verification::exact_sum/g' "$FIXTURES/negative_control.stdout"; exit 1 ;;
esac
cat "$FIXTURES/${3#verification::}.stdout"
"#).unwrap();
        fs::set_permissions(&worker, fs::Permissions::from_mode(0o700)).unwrap();
        let pin = Hash::file(&worker).unwrap().to_string();
        Self { dir, worker, pin }
    }
    fn run(&self, gate: Option<Hash>, id: &str, mode: &str) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_cargo-verilemma"));
        let fixtures =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/kani/0.68.0");
        command
            .current_dir(self.dir.path())
            .env("FIXTURES", fixtures)
            .env("MODE", mode)
            .arg("verilemma");
        if let Some(hash) = gate {
            command.args(["gate", "--run", &hash.to_string()]);
        } else {
            command.arg("check");
        }
        command
            .args([
                "--manifest-path",
                "project/verilemma.toml",
                "--contracts",
                "project/contracts.lock",
                "--worker",
                "worker",
                "--worker-sha256",
                &self.pin,
                "--target",
                "aarch64-apple-darwin",
                "--run-id",
                id,
                "--store",
                "evidence",
            ])
            .output()
            .unwrap()
    }
}
fn digest(output: Output) -> Hash {
    assert!(output.status.success(), "{:?}", output);
    String::from_utf8(output.stdout)
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap()
}
#[test]
fn gate_rechecks_raw_records_and_fresh_identity_without_running_worker() {
    let project = Project::new();
    let hash = digest(project.run(None, "first", "pass"));
    assert!(project.run(Some(hash), "first", "never").status.success());
    assert_eq!(
        project.run(Some(hash), "later", "never").status.code(),
        Some(4)
    );
    let store = Store::existing(&project.dir.path().join("evidence")).unwrap();
    let mut run = store.load(hash).unwrap();
    run.records[0].finding.outcome = Outcome::Unknown;
    let altered = store.save(&run).unwrap();
    let result = project.run(Some(altered), "first", "never");
    assert_eq!(result.status.code(), Some(4));
    assert!(String::from_utf8_lossy(&result.stderr).contains("differs from raw"));
    fs::write(project.dir.path().join("project/new.rs"), "changed").unwrap();
    assert_eq!(
        project.run(Some(hash), "first", "never").status.code(),
        Some(4)
    );
}
#[test]
fn interrupted_malformed_and_changed_inputs_cannot_pass() {
    let project = Project::new();
    for (mode, code) in [
        ("timeout", 3),
        ("mutate", 4),
        ("invalid", 4),
        ("failure", 4),
    ] {
        let output = project.run(None, "test", mode);
        assert_eq!(output.status.code(), Some(code), "{output:?}");
    }
    fs::write(&project.worker, "exit 0").unwrap();
    assert_eq!(project.run(None, "test", "pass").status.code(), Some(4));
}

#[test]
fn both_commands_block_a_counterexample() {
    use serde_json::json;
    let project = Project::new();
    let mut report: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../../tests/fixtures/kani/0.68.0/exact_sum.stdout"
    ))
    .unwrap();
    let row = &mut report["verification_results"]["results"][0];
    row["status"] = json!("Failure");
    let assertion = row["checks"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|c| c["description"] == "assertion failed: add(a, b).map(u16::from) == Some(sum)")
        .unwrap();
    assertion["status"] = json!("Failure");
    report["verification_results"]["summary"]["failed"] = json!(1);
    report["verification_results"]["summary"]["successful"] = json!(0);
    report["property_details"][0]["property_details"]["passed"] = json!(34);
    report["property_details"][0]["property_details"]["failed"] = json!(1);
    report["error_details"][0] = json!({"harness_id":"verification::exact_sum","has_errors":true,
        "error_type":"assertion_failure","failed_properties_type":"PanicsOnly","exit_status":"properties_failed"});
    fs::write(
        project.dir.path().join("counterexample.json"),
        report.to_string(),
    )
    .unwrap();
    let result = project.run(None, "failed", "counterexample");
    assert_eq!(result.status.code(), Some(2), "{result:?}");
    assert!(
        String::from_utf8_lossy(&result.stderr)
            .contains("ADD-01: counterexample in verification::exact_sum")
    );
    let id = String::from_utf8(result.stdout)
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(
        project.run(Some(id), "failed", "never").status.code(),
        Some(2)
    );
}

#[test]
fn workspace_features_are_forwarded_and_target_drift_is_rejected() {
    let project = Project::new();
    let root = project.dir.path().join("project");
    let manifest = fs::read_to_string(root.join("verilemma.toml")).unwrap();
    let lock = fs::read_to_string(root.join("contracts.lock")).unwrap();
    for (target, expected) in [("aarch64-apple-darwin", 0), ("x86_64-unknown-linux-gnu", 4)] {
        let input = format!(
            "{manifest}\n[workspace]\npackages = [\"minimal-arithmetic\"]\ntarget = \"{target}\"\nfeatures = [\"proofs\", \"extra\"]\n"
        );
        let reviewed = lock.replace(
            &Hash::bytes(manifest.as_bytes()).to_string(),
            &Hash::bytes(input.as_bytes()).to_string(),
        );
        fs::write(root.join("verilemma.toml"), input).unwrap();
        fs::write(root.join("contracts.lock"), reviewed).unwrap();
        let result = project.run(None, "workspace-test", "workspace");
        assert_eq!(result.status.code(), Some(expected), "{result:?}");
        if expected == 0 {
            assert!(
                project
                    .run(Some(digest(result)), "workspace-test", "never")
                    .status
                    .success()
            );
        } else {
            assert!(String::from_utf8_lossy(&result.stderr).contains("workspace target"));
        }
    }
}
