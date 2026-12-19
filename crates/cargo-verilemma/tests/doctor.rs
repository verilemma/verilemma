#![cfg(unix)]
use std::{fs, os::unix::fs::PermissionsExt, process::Command};

#[test]
fn doctor_handles_missing_cargo_without_loading_a_manifest() {
    let output = Command::new(env!("CARGO_BIN_EXE_cargo-verilemma"))
        .env("CARGO", "/missing/verilemma-cargo")
        .args(["doctor", "--manifest-path", "missing.toml"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(4));
    assert!(String::from_utf8_lossy(&output.stderr).contains("cannot launch Cargo"));
}

#[test]
fn diagnoses_version_mismatch_missing_backend_and_unexpected_output() {
    let root = std::env::temp_dir().join(format!("verilemma-probe-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let cargo = root.join("cargo");
    fs::write(
        &cargo,
        r#"#!/bin/sh
[ "$*" = "kani --version" ] || exit 99
case "$FIXTURE" in
    release) echo 'Kani Rust Verifier 0.68.0 (cargo plugin)'; echo 'CBMC 6.11.0' ;;
    missing) echo 'no such command: kani' >&2; exit 101 ;;
    malformed) echo 'other 0.1.0' ;;
    *) echo 'kani 0.1.0' ;;
esac
"#,
    )
    .unwrap();
    fs::set_permissions(&cargo, fs::Permissions::from_mode(0o700)).unwrap();
    let run = |fixture: &str, version: &str| {
        Command::new(env!("CARGO_BIN_EXE_cargo-verilemma"))
            .current_dir(&root)
            .env("CARGO", &cargo)
            .env("FIXTURE", fixture)
            .args(["verilemma", "doctor", "--expect-kani", version])
            .output()
            .unwrap()
    };
    assert!(run("release", "0.68.0").status.success());
    assert!(run("ok", "0.1.0").status.success());
    for (fixture, version, diagnostic) in [
        ("ok", "0.1.1", "expected 0.1.1, found 0.1.0"),
        ("missing", "0.1.0", "Kani unavailable"),
        ("malformed", "0.1.0", "unrecognized"),
    ] {
        let output = run(fixture, version);
        assert_eq!(output.status.code(), Some(4));
        assert!(String::from_utf8_lossy(&output.stderr).contains(diagnostic));
        assert!(output.stdout.is_empty());
    }
    fs::remove_dir_all(root).unwrap();
}
