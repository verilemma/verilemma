use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
use verilemma::backend::{Finding, Outcome, ProcessStatus};
use verilemma::evidence::{Hash, Inputs, Record, Run, Store};

fn fixture(root: &Path) -> (Hash, Run) {
    let store = Store::open(root).unwrap();
    let tool = tempfile::NamedTempFile::new().unwrap();
    let run = Run {
        run_id: "fixture".into(),
        profile: "ci".into(),
        inputs: Inputs::capture(
            Hash::bytes(b"tree"),
            b"policy",
            b"spec",
            [("mock", tool.path())],
        )
        .unwrap(),
        records: vec![Record {
            status: ProcessStatus::Exited(1),
            finding: Finding {
                property_id: "P1".into(),
                entry: "test::a".into(),
                outcome: Outcome::Counterexample,
            },
            domain: Some("u8".into()),
            unwind: 3,
            complete_unwinding: false,
            covers: vec![],
            assumptions: vec!["nonempty".into()],
            stdout: store.put(b"private raw output").unwrap(),
            stderr: store.put(b"").unwrap(),
        }],
    };
    (store.save(&run).unwrap(), run)
}

fn show(root: &Path, id: &str, format: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cargo-verilemma"))
        .args(["report", "--store"])
        .arg(root)
        .args(["--run", id, "--format", format])
        .output()
        .unwrap()
}

#[test]
fn preserves_recorded_scope_and_failures_in_both_formats() {
    let root = tempfile::tempdir().unwrap();
    let (id, run) = fixture(root.path());
    let out = show(root.path(), &id.to_string(), "text");
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    for label in [
        "policy not evaluated",
        "Counterexample",
        "u8",
        "unwind=3",
        "nonempty",
    ] {
        assert!(text.contains(label));
    }
    assert!(!text.contains("private raw output"));
    let out = show(root.path(), &format!("sha256:{id}"), "json");
    assert!(out.status.success());
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(doc["schema_version"], 1);
    assert_eq!(doc["policy_evaluated"], false);
    assert_eq!(doc["evidence_sha256"], id.to_string());
    assert_eq!(
        serde_json::from_value::<Run>(doc["run"].clone()).unwrap(),
        run
    );
}

#[test]
fn rejects_corrupt_or_missing_objects_without_partial_output() {
    let root = tempfile::tempdir().unwrap();
    let (id, run) = fixture(root.path());
    fs::write(
        root.path().join(run.records[0].stdout.to_string()),
        b"changed",
    )
    .unwrap();
    for digest in [
        id.to_string(),
        Hash::bytes(b"missing").to_string(),
        "../../bad".into(),
    ] {
        let out = show(root.path(), &digest, "json");
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
    }
}

#[test]
fn sarif_preserves_scope_and_excludes_raw_logs() {
    let root = tempfile::tempdir().unwrap();
    let (id, mut run) = fixture(root.path());
    let out = show(root.path(), &id.to_string(), "sarif");
    assert!(out.status.success());
    assert!(!String::from_utf8_lossy(&out.stdout).contains("private raw output"));
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(doc["version"], "2.1.0");
    let report = &doc["runs"][0];
    assert_eq!(report["properties"]["policyEvaluated"], false);
    assert_eq!(report["properties"]["evidenceSha256"], id.to_string());
    let result = &report["results"][0];
    assert_eq!(result["level"], "error");
    assert_eq!(result["properties"]["assumptions"][0], "nonempty");
    assert!(result.get("locations").is_none());

    let store = Store::existing(root.path()).unwrap();
    run.records[0].status = ProcessStatus::TimedOut;
    run.records[0].stdout = store.put(b"{truncated").unwrap();
    let out = show(root.path(), &store.save(&run).unwrap().to_string(), "sarif");
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(doc["runs"][0]["results"][0]["kind"], "review");
}

#[test]
fn sarif_checks_each_export_before_printing_anything() {
    let root = tempfile::tempdir().unwrap();
    let (_, mut run) = fixture(root.path());
    let store = Store::existing(root.path()).unwrap();
    let mut export: serde_json::Value = serde_json::from_slice(include_bytes!(
        "../../../tests/fixtures/kani/0.68.0/negative_control.stdout"
    ))
    .unwrap();
    let mut r = run.records[0].clone();
    r.finding.entry = "verification::negative_control".into();
    r.finding.property_id = "P2".into();
    r.stdout = store.put(&serde_json::to_vec(&export).unwrap()).unwrap();
    run.records.push(r);
    let render = |run: &Run| show(root.path(), &store.save(run).unwrap().to_string(), "sarif");
    let out = render(&run);
    assert!(out.status.success(), "{out:?}");
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let location = &doc["runs"][0]["results"][1]["locations"][0]["physicalLocation"];
    assert_eq!(location["region"]["startLine"], 24);
    assert_eq!(location["artifactLocation"]["uri"], "src/verification.rs");
    for bad in [
        "../x.rs",
        "/tmp/x.rs",
        "file:///tmp/x.rs",
        "a//b.rs",
        "a/./b.rs",
        "a/%2e%2e/b.rs",
        "C:\\x.rs",
        "a?b.rs",
        "a#b.rs",
        "a\nb.rs",
    ] {
        export["harness_metadata"][0]["source"]["file"] = bad.into();
        for c in export["verification_results"]["results"][0]["checks"]
            .as_array_mut()
            .unwrap()
        {
            if c["status"] == "Failure" {
                c["location"]["file"] = bad.into();
            }
        }
        run.records[1].stdout = store.put(&serde_json::to_vec(&export).unwrap()).unwrap();
        let out = render(&run);
        assert_eq!(out.status.code(), Some(4), "{bad}");
        assert!(out.stdout.is_empty());
        assert!(String::from_utf8_lossy(&out.stderr).contains("unsafe SARIF"));
    }
}
