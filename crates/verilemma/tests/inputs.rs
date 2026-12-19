use std::fs;
use verilemma::evidence::{Hash, Inputs};

#[test]
fn binds_tool_roles_and_exact_review_inputs() {
    let tmp = tempfile::tempdir().unwrap();
    let tool = tmp.path().join("backend");
    fs::write(&tool, "release one").unwrap();
    let capture = |p: &[u8], s: &[u8], role: &str| {
        Inputs::capture(Hash::bytes(b"tree"), p, s, [(role, tool.as_path())]).unwrap()
    };
    let expected = capture(b"policy", b"spec", "kani");
    assert!(
        expected
            .compare(&capture(b"policy", b"spec", "kani"))
            .is_ok()
    );
    assert!(
        expected
            .compare(&capture(b"policy", b"other", "kani"))
            .is_err()
    );
    assert!(
        expected
            .compare(&capture(b"other", b"spec", "kani"))
            .is_err()
    );
    assert!(
        expected
            .compare(&capture(b"policy", b"spec", "solver"))
            .is_err()
    );
    fs::write(&tool, "release two").unwrap();
    assert_eq!(
        expected
            .compare(&capture(b"policy", b"spec", "kani"))
            .unwrap_err(),
        "tool digest mismatch: kani"
    );
}

#[test]
fn rejects_missing_or_duplicate_tools() {
    let file = tempfile::NamedTempFile::new().unwrap();
    let entry = ("compiler", file.path());
    let source = Hash::bytes(b"tree");
    assert!(Inputs::capture(source, b"p", b"s", []).is_err());
    assert!(Inputs::capture(source, b"p", b"s", [entry, entry]).is_err());
    assert!(Inputs::capture(source, b"", b"s", [entry]).is_err());
}
