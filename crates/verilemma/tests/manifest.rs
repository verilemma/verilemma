use verilemma::config::parse;

const VALID: &str = include_str!("../../../examples/minimal-arithmetic/verilemma.toml");

#[test]
fn rejects_invalid_declarations_even_in_unused_profiles() {
    for (old, new) in [
        ("schema_version = 1", "schema_version = 2"),
        ("schema_version = 1", "unknown = true"),
        ("[profiles.smoke]", "[profiles.smoke]\nallow_unknown = true"),
        ("require = [\"ADD-01\"]", "require = []"),
        ("require = [\"ADD-01\"]", "require = [\"missing\"]"),
        ("ADD-02\", \"ADD-01", "ADD-01\", \"ADD-01"),
        ("id = \"ADD-02\"", "id = \"ADD-01\""),
        ("Overflow returns None", "  "),
        ("minimal_arithmetic::add", "invalid path"),
        ("verification::overflow", "::"),
        ("kani", "unsupported"),
        ("unwind = 1", "unwind = 0"),
        ("unwind = 1", "unwind = 1, skip = true"),
        ("backend =", "extra = true\nbackend ="),
    ] {
        let input = VALID.replace(old, new);
        assert_ne!(input, VALID);
        assert!(parse(&input).is_err(), "accepted {new}");
    }
}

#[test]
fn resolves_only_requested_ids_in_stable_order() {
    let registry = parse(VALID).unwrap();
    let ids = |name| {
        registry
            .plan(name)
            .unwrap()
            .map(|p| p.id.as_str())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids("ci"), ["ADD-01", "ADD-02"]);
    assert_eq!(ids("smoke"), ["ADD-01"]);
    assert!(registry.plan("unknown").is_err());
}
