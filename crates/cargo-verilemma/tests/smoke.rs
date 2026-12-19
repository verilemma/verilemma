#![cfg(unix)]
use std::{fs, os::unix::fs::PermissionsExt, path::Path, process::Command};

#[test]
fn smoke_requires_successful_runner_and_complete_results() {
    let dir = tempfile::tempdir().unwrap();
    let python = dir.path().join("python3");
    fs::write(
        &python,
        r#"#!/bin/sh
[ "$1" = "-B" ] && [ "$3" = "--output" ] || exit 8
case "$2" in
  */smoke.py) [ "$#" = 4 ] || exit 9 ;;
  */native.py) [ "$5" = "--toolchain" ] && [ "$6" = "native tools" ] || exit 9 ;;
  *) exit 10 ;;
esac
/bin/mkdir "$4" || exit 11
printf '%s' "$SUMMARY" > "$4/summary.json"
exit "$CODE"
"#,
    )
    .unwrap();
    fs::set_permissions(python, fs::Permissions::from_mode(0o700)).unwrap();
    let run = |name: &str, summary: &str, status: &str, native: bool| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_cargo-verilemma"));
        cmd.current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
            .env("PATH", dir.path())
            .env("SUMMARY", summary)
            .env("CODE", status)
            .args(["verilemma", "kani-smoke", "--output"])
            .arg(dir.path().join(name));
        if native {
            cmd.args(["--native-toolchain", "native tools"]);
        }
        cmd.output().unwrap()
    };
    let ok = r#"{"exact_sum":"successful","overflow":"successful","negative_control":"expected failure"}"#;
    assert!(run("docker results", ok, "0", false).status.success());
    assert!(run("native", ok, "0", true).status.success());
    for (name, summary, status) in [
        ("native", ok, "0"),
        ("failed", ok, "1"),
        ("incomplete", "{}", "0"),
        ("invalid", "{", "0"),
        ("wrong", &ok.replace("expected failure", "successful"), "0"),
    ] {
        let output = run(name, summary, status, false);
        assert_eq!(output.status.code(), Some(4));
        assert!(!String::from_utf8_lossy(&output.stdout).contains("experiment completed"));
    }
}
