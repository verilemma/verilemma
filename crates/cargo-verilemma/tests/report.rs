use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
use verilemma_backend::{Finding, Outcome, ProcessStatus};
use verilemma_evidence::{Hash, Inputs, Record, Run, Store};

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
