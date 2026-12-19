#![cfg(unix)]
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output},
};
use verilemma::backend::Outcome;
use verilemma::evidence::{Hash, Store};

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

#[test]
fn linux_workspace_replay_binds_the_image_to_both_obligations() {
    let tmp = tempfile::tempdir().unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let worker = tmp.path().join("replay");
    fs::write(
        &worker,
        r#"#!/bin/sh
set -eu
test "$1" = --image
test "$2" = "$IMAGE"
test "$3" = --limits
test "$4" = 90
test "$5" = 2048
shift 3
test "$3" = --workspace-v2
test "$4" = proofs
test -f "$5/Cargo.lock"
test "$8" = 1
test "$9" = x86_64-unknown-linux-gnu
if [ -e "$SYNC/timeout" ]; then exit 124; fi
if [ "$PARALLEL" = yes ]; then
  if [ "$6" = demo-limits ]; then
    touch "$SYNC/ready"
  else
    attempts=0
    until [ -e "$SYNC/ready" ]; do
      attempts=$((attempts + 1))
      if [ "$attempts" -gt 100 ]; then exit 8; fi
      sleep 0.05
    done
  fi
fi
case "$6:$7" in
  demo-counter:proofs::monotone) cat "$CORPUS/counter.json" ;;
  demo-limits:proofs::upper_bound) cat "$CORPUS/limits.json" ;;
  *) exit 1 ;;
esac
"#,
    )
    .unwrap();
    fs::set_permissions(&worker, fs::Permissions::from_mode(0o700)).unwrap();
    let image = "sha256:d53b5524997b8e4875d50781dd3b070ffe17b19ae589f866194a52b6f8b1c6db";
    let run = |gate: Option<Hash>, selected: &str| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_cargo-verilemma"));
        let parallel = std::thread::available_parallelism().is_ok_and(|n| n.get() > 1);
        cmd.env("SYNC", tmp.path())
            .env("PARALLEL", if parallel { "yes" } else { "no" });
        cmd.current_dir(&root).env("IMAGE", image).env(
            "CORPUS",
            root.join("tests/fixtures/kani/0.68.0/linux-workspace"),
        );
        if let Some(id) = gate {
            cmd.args(["gate", "--run", &id.to_string()]);
        } else {
            cmd.arg("check");
        }
        cmd.args([
            "--manifest-path",
            "examples/feature-workspace/linux-verilemma.toml",
            "--contracts",
            "examples/feature-workspace/linux-contracts.lock",
            "--target",
            "x86_64-unknown-linux-gnu",
            "--run-id",
            "offline-regression",
            "--worker-image",
            selected,
            "--worker-sha256",
            &Hash::file(&worker).unwrap().to_string(),
        ])
        .arg("--worker")
        .arg(&worker)
        .arg("--store")
        .arg(tmp.path().join("store"))
        .output()
        .unwrap()
    };
    let id = digest(run(None, image));
    let records = Store::existing(&tmp.path().join("store"))
        .unwrap()
        .load(id)
        .unwrap()
        .records;
    assert_eq!(records[0].finding.property_id, "COUNT-01");
    assert_eq!(records[1].finding.property_id, "LIMIT-01");
    fs::write(tmp.path().join("timeout"), "").unwrap();
    assert_eq!(run(None, image).status.code(), Some(3));
    let gate = run(Some(id), image);
    assert!(gate.status.success(), "{gate:?}");
    assert!(String::from_utf8_lossy(&gate.stdout).contains("2 bounded obligations"));
    let mismatch = run(Some(id), &"a".repeat(64));
    assert_eq!(mismatch.status.code(), Some(4));
    assert!(String::from_utf8_lossy(&mismatch.stderr).contains("tool inventory mismatch"));
}

#[test]
fn a_worker_without_an_image_cannot_ignore_memory_limits() {
    let project = Project::new();
    let root = project.dir.path().join("project");
    let old = fs::read_to_string(root.join("verilemma.toml")).unwrap();
    let input = format!("{old}\n[backends.kani]\ntimeout_secs=30\nmax_memory_mib=2048\njobs=2\n");
    let lock = fs::read_to_string(root.join("contracts.lock"))
        .unwrap()
        .replace(
            &Hash::bytes(old.as_bytes()).to_string(),
            &Hash::bytes(input.as_bytes()).to_string(),
        );
    fs::write(root.join("verilemma.toml"), input).unwrap();
    fs::write(root.join("contracts.lock"), lock).unwrap();
    let result = project.run(None, "budget", "never");
    assert_eq!(result.status.code(), Some(3), "{result:?}");
    assert!(String::from_utf8_lossy(&result.stderr).contains("require the Linux image worker"));
}
