use std::fs;
use verilemma::backend::{Finding, Outcome, ProcessStatus};
use verilemma::evidence::{Hash, Inputs, Record, Run, Store};

fn fixture(store: &Store) -> Run {
    let tool = tempfile::NamedTempFile::new().unwrap();
    Run {
        run_id: "run-1".into(),
        profile: "ci".into(),
        inputs: Inputs::capture(
            Hash::bytes(b"source"),
            b"policy",
            b"spec",
            [("mock", tool.path())],
        )
        .unwrap(),
        records: vec![Record {
            status: ProcessStatus::Exited(1),
            finding: Finding {
                property_id: "A".into(),
                entry: "proof::a".into(),
                outcome: Outcome::Counterexample,
            },
            domain: None,
            unwind: 5,
            complete_unwinding: false,
            covers: vec![],
            assumptions: vec![],
            stdout: store.put(b"raw\x00\xff").unwrap(),
            stderr: store.put(b"diagnostic").unwrap(),
        }],
    }
}

#[test]
fn preserves_raw_bytes_and_negative_findings() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open(root.path()).unwrap();
    let run = fixture(&store);
    let id = store.save(&run).unwrap();
    assert_eq!(id, store.save(&run).unwrap());
    assert_eq!(store.load(id).unwrap(), run);
    assert_eq!(store.read(run.records[0].stdout).unwrap(), b"raw\x00\xff");
}

#[test]
fn refuses_corrupt_existing_objects_even_on_republication() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open(root.path()).unwrap();
    let run = fixture(&store);
    let id = store.save(&run).unwrap();
    let path = root.path().join(run.records[0].stderr.to_string());
    fs::write(&path, b"changed").unwrap();
    assert!(store.load(id).is_err());
    assert!(store.put(b"diagnostic").is_err());
    assert_eq!(fs::read(&path).unwrap(), b"changed");
    fs::remove_file(&path).unwrap();
    assert!(store.save(&run).is_err());
}

#[test]
fn rejects_altered_metadata_and_unknown_schema() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::open(root.path()).unwrap();
    let run = fixture(&store);
    let id = store.save(&run).unwrap();
    let mut json: serde_json::Value = serde_json::from_slice(&store.read(id).unwrap()).unwrap();
    json["version"] = 2.into();
    let altered = serde_json::to_vec(&json).unwrap();
    assert!(store.load(store.put(&altered).unwrap()).is_err());
    fs::write(root.path().join(id.to_string()), altered).unwrap();
    assert!(store.load(id).is_err());
}
