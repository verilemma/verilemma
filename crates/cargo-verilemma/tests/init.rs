use std::{fs, process::Command};

#[test]
fn starter_is_plannable_and_reinitialization_preserves_edits() {
    let dir = std::env::temp_dir().join(format!("verilemma-init-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_cargo-verilemma"))
            .current_dir(&dir)
            .args(args)
            .output()
            .unwrap()
    };
    assert!(run(&["verilemma", "init"]).status.success());
    let plan = run(&["plan"]);
    assert!(plan.status.success());
    assert!(String::from_utf8_lossy(&plan.stdout).contains("EXAMPLE-01"));

    let path = dir.join("verilemma.toml");
    fs::write(&path, "local edits").unwrap();
    let retry = run(&["init"]);
    assert_eq!(retry.status.code(), Some(4));
    assert!(String::from_utf8_lossy(&retry.stderr).contains("refusing to overwrite"));
    assert_eq!(fs::read_to_string(&path).unwrap(), "local edits");

    assert!(
        run(&["init", "--manifest-path", "custom.toml"])
            .status
            .success()
    );
    assert!(
        run(&["list", "--manifest-path", "custom.toml"])
            .status
            .success()
    );
    assert_eq!(
        run(&["init", "--manifest-path", "missing/file.toml"])
            .status
            .code(),
        Some(4)
    );
    fs::remove_dir_all(dir).unwrap();
}
