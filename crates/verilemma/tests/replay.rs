use std::{fs, path::Path};
use verilemma::{
    Replay, ReplayError,
    backend::{Finding, Outcome, ProcessStatus},
    evidence::{Hash, Inputs, Record, Run, Store, fingerprint},
    policy::{Mismatch, Rejection},
};

const MANIFEST: &str = include_str!("../../../examples/minimal-arithmetic/verilemma.toml");
const LOCK: &str = include_str!("../../../examples/minimal-arithmetic/contracts.lock");

fn exercise(test: impl FnOnce(&Replay<'_>, &Path, &Store, Hash, Run)) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("project");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(
        root.join("src/verification.rs"),
        include_bytes!("../../../examples/minimal-arithmetic/src/verification.rs"),
    )
    .unwrap();
    fs::write(root.join("untracked"), "input").unwrap();
    fs::create_dir(root.join("target")).unwrap();
    fs::write(root.join("target/stale"), "old").unwrap();
    let tool = tempfile::NamedTempFile::new().unwrap();
    let replay = Replay {
        manifest: MANIFEST,
        lock: LOCK,
        profile: "ci",
        tools: &[("mock", tool.path())],
    };
    let store = Store::open(&dir.path().join("store")).unwrap();
    let inputs = Inputs::capture(
        fingerprint(&root, MANIFEST.as_bytes(), "ci").unwrap(),
        MANIFEST.as_bytes(),
        LOCK.as_bytes(),
        replay.tools.iter().copied(),
    )
    .unwrap();
    let (registry, contracts) = verilemma::contracts::check(MANIFEST, LOCK, |p| {
        fs::read(root.join(p)).map_err(|e| e.to_string())
    })
    .unwrap();
    let records = registry
        .plan("ci")
        .unwrap()
        .map(|p| Record {
            status: ProcessStatus::Exited(0),
            finding: Finding {
                property_id: p.id.clone(),
                entry: p.entry.clone(),
                outcome: Outcome::Passed,
            },
            domain: Some(contracts[&p.id].domain.clone()),
            unwind: 1,
            complete_unwinding: true,
            covers: contracts[&p.id].covers.clone(),
            assumptions: vec![],
            stdout: store.put(b"mock").unwrap(),
            stderr: store.put(b"").unwrap(),
        })
        .collect();
    let mut run = Run {
        run_id: "old".into(),
        profile: "ci".into(),
        inputs,
        records,
    };
    let baseline = store.save(&run).unwrap();
    run.run_id = "fresh".into();
    test(&replay, &root, &store, baseline, run);
}

#[test]
fn clean_replay_accepts_reordered_obligations_and_removes_copy() {
    exercise(|replay, root, store, old, mut run| {
        let mut scratch = None;
        let result = replay
            .run(root, store, old, "fresh", |path, id| {
                assert_eq!(id, run.run_id);
                assert_ne!(path, root);
                assert!(!path.join("target").exists());
                assert_eq!(fs::read(path.join("untracked")).unwrap(), b"input");
                scratch = Some(path.to_owned());
                run.records.reverse();
                Ok(store.save(&run).unwrap())
            })
            .unwrap();
        assert_eq!(store.load(result).unwrap(), run);
        assert!(!scratch.unwrap().exists());
    });
}

#[test]
fn rejects_stale_and_missing_results() {
    exercise(|replay, root, store, old, mut run| {
        assert!(matches!(
            replay.run(root, store, old, "old", |_, _| panic!()),
            Err(ReplayError::ReusedId)
        ));
        assert!(matches!(
            replay.run(root, store, old, "fresh", |_, _| Ok(old)),
            Err(ReplayError::Candidate(Rejection::StaleRun))
        ));
        run.records.pop();
        assert!(matches!(
            replay.run(root, store, old, "fresh", |_, _| Ok(store
                .save(&run)
                .unwrap())),
            Err(ReplayError::Candidate(Rejection::Obligations(
                Mismatch::Missing(_)
            )))
        ));
    });
}

#[test]
fn rejects_source_changes_before_and_during_collection() {
    exercise(|replay, root, store, old, run| {
        let candidate = store.save(&run).unwrap();
        assert!(matches!(
            replay.run(root, store, old, "fresh", |path, _| {
                fs::write(path.join("untracked"), "new").unwrap();
                Ok(candidate)
            }),
            Err(ReplayError::Storage(_))
        ));
        assert_eq!(fs::read(root.join("untracked")).unwrap(), b"input");
        fs::write(root.join("untracked"), "new").unwrap();
        assert!(matches!(
            replay.run(root, store, old, "fresh", |_, _| panic!()),
            Err(ReplayError::Baseline(Rejection::Inputs(_)))
        ));
    });
}

#[test]
fn rejects_changed_tool_and_collector_failure() {
    exercise(|replay, root, store, old, run| {
        assert!(matches!(
            replay.run(root, store, old, "fresh", |_, _| Err("offline".into())),
            Err(ReplayError::Collector(_))
        ));
        assert!(matches!(
            replay.run(root, store, old, "fresh", |_, _| {
                fs::write(replay.tools[0].1, "replacement").unwrap();
                Ok(store.save(&run).unwrap())
            }),
            Err(ReplayError::Candidate(Rejection::Inputs(_)))
        ));
    });
}

#[test]
fn worker_outputs_must_stay_outside_the_clean_tree() {
    exercise(|replay, root, store, old, run| {
        let candidate = store.save(&run).unwrap();
        for name in ["target", ".git", ".local-history"] {
            let result = replay.run(root, store, old, "fresh", |path, _| {
                fs::create_dir(path.join(name)).unwrap();
                Ok(candidate)
            });
            assert!(matches!(result, Err(ReplayError::Storage(_))));
        }
    });
}
