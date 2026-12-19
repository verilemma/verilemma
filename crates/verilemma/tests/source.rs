use std::{fs, process::Command};
use verilemma::evidence::fingerprint;

#[test]
fn tracks_edits_even_outside_the_git_index() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let git = |args: &[&str]| {
        assert!(
            Command::new("git")
                .env_remove("GIT_DIR")
                .env_remove("GIT_WORK_TREE")
                .env_remove("GIT_INDEX_FILE")
                .current_dir(root)
                .args(args)
                .status()
                .unwrap()
                .success()
        )
    };
    git(&["init", "-q", "--object-format=sha256"]);
    let source = root.join("lib.rs");
    fs::write(&source, "first").unwrap();
    git(&["add", "lib.rs"]);
    let hash = || fingerprint(root, b"features = []", "ci").unwrap();
    let original = hash();
    fs::write(&source, "other").unwrap();
    assert_ne!(original, hash());
    fs::write(&source, "first").unwrap();
    assert_eq!(original, hash());
    fs::write(root.join("new.rs"), "").unwrap();
    let added = hash();
    assert_ne!(original, added);
    fs::rename(root.join("new.rs"), root.join("Cargo.lock")).unwrap();
    assert_ne!(added, hash());
    let locked = hash();
    fs::write(root.join("Cargo.lock"), "new").unwrap();
    assert_ne!(locked, hash());
    assert_ne!(
        hash(),
        fingerprint(root, b"features = ['a']", "ci").unwrap()
    );
    assert_ne!(
        hash(),
        fingerprint(root, b"features = []", "nightly").unwrap()
    );
}

#[test]
fn independent_of_location_order_and_root_build_outputs() {
    let a = tempfile::tempdir().unwrap();
    let b = tempfile::tempdir().unwrap();
    for (dir, files) in [(a.path(), ["x", "y"]), (b.path(), ["y", "x"])] {
        for file in files {
            fs::write(dir.join(file), file).unwrap();
        }
    }
    for ignored in ["target", ".local-history", ".git"] {
        fs::create_dir(a.path().join(ignored)).unwrap();
        fs::write(a.path().join(ignored).join("generated"), "x").unwrap();
    }
    assert_eq!(
        fingerprint(a.path(), b"", "ci").unwrap(),
        fingerprint(b.path(), b"", "ci").unwrap()
    );
}

#[cfg(unix)]
#[test]
fn rejects_symlink_inputs() {
    let tmp = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(".", tmp.path().join("loop")).unwrap();
    assert!(fingerprint(tmp.path(), b"", "ci").is_err());
}
