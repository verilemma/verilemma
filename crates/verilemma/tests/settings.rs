use verilemma::config::parse;

const VALID: &str = include_str!("../../../examples/minimal-arithmetic/verilemma.toml");
const SETTINGS: &str = r#"
[workspace]
packages = ["minimal-arithmetic"]
target = "x86_64-unknown-linux-gnu"
features = ["verification"]

[backends.kani]
timeout_secs = 180
max_memory_mib = 8192
jobs = 2
"#;

#[test]
fn retains_requested_scope_and_limits() {
    let r = parse(&format!("{VALID}{SETTINGS}")).unwrap();
    let w = r.settings().workspace.as_ref().unwrap();
    assert_eq!(w.features, ["verification"]);
    assert!(!w.all_features);
    assert_eq!(r.settings().kani.as_ref().unwrap().jobs.get(), 2);
    assert!(parse(VALID).unwrap().settings().workspace.is_none());
}

#[test]
fn rejects_invalid_scope_and_limits() {
    for (old, new) in [
        ("minimal-arithmetic", "outside"),
        (
            "minimal-arithmetic",
            "minimal-arithmetic\",\"minimal-arithmetic",
        ),
        ("x86_64-unknown-linux-gnu", "x86_64--linux"),
        ("x86_64-unknown-linux-gnu", "../file.json"),
        ("features =", "all_features = true\nfeatures ="),
        ("verification", "a\",\"a"),
        ("verification", "--option"),
        ("timeout_secs = 180", "timeout_secs = 0"),
        ("max_memory_mib = 8192", "max_memory_mib = -1"),
        ("jobs = 2", "jobs = 4294967296"),
        ("jobs = 2", "jobs = 0"),
        ("jobs = 2", "jobs = 2\nignore_failure = true"),
    ] {
        let changed = SETTINGS.replace(old, new);
        assert_ne!(changed, SETTINGS);
        assert!(
            parse(&format!("{VALID}{changed}")).is_err(),
            "accepted {new}"
        );
    }
}
