use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cargo-verilemma"))
        .current_dir(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../examples/minimal-arithmetic"
        ))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn cargo_style_plan_is_explicitly_non_authoritative() {
    let output = run(&["verilemma", "plan", "--profile", "smoke"]);
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("no verification performed"));
    assert!(stdout.contains("ADD-01"));
    assert!(!stdout.contains("ADD-02"));
}

#[test]
fn direct_list_shows_all_claims() {
    let output = run(&["list", "--properties"]);
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout.lines().count(), 2);
    assert!(stdout.contains("Overflow returns None"));
}

#[test]
fn invalid_inputs_produce_no_partial_plan() {
    for args in [
        ["plan", "--profile", "missing"],
        ["plan", "--manifest-path", "missing.toml"],
        ["plan", "--manifest-path", "Cargo.toml"],
    ] {
        let output = run(&args);
        assert_eq!(output.status.code(), Some(4));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}

#[test]
fn no_verification_command_can_report_success() {
    for cmd in ["check", "gate", "prove"] {
        assert!(!run(&[cmd]).status.success());
    }
}

#[test]
fn contract_plan_validates_before_printing() {
    let output = run(&[
        "plan",
        "--contracts",
        "contracts.lock",
        "--profile",
        "smoke",
    ]);
    assert!(output.status.success());
    let plan = String::from_utf8(output.stdout).unwrap();
    assert!(plan.contains("maximum representable sum"));
    assert!(!plan.contains("ADD-02"));
    for file in ["missing.lock", "Cargo.toml"] {
        let output = run(&["plan", "--contracts", file]);
        assert_eq!(output.status.code(), Some(4));
        assert!(output.stdout.is_empty());
    }
}

#[cfg(unix)]
#[test]
fn discovers_real_workspace_with_contracts_before_printing() {
    let out = run(&[
        "plan",
        "--cargo-manifest-path",
        "../../Cargo.toml",
        "--contracts",
        "contracts.lock",
    ]);
    assert!(out.status.success(), "{:?}", out.stderr);
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(text.matches("Cargo target: minimal_arithmetic").count(), 2);
    assert!(text.contains("minimal-arithmetic/src/lib.rs"));
    let invalid = run(&["plan", "--cargo-manifest-path", "missing.toml"]);
    assert_eq!(invalid.status.code(), Some(4));
    assert!(invalid.stdout.is_empty());
}
