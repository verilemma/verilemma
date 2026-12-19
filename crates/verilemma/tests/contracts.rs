use verilemma::config::contracts::check;

const MANIFEST: &str = include_str!("../../../examples/minimal-arithmetic/verilemma.toml");
const LOCK: &str = include_str!("../../../examples/minimal-arithmetic/contracts.lock");
const SOURCE: &str = include_str!("../../../examples/minimal-arithmetic/src/verification.rs");

#[test]
fn matching_contracts_read_shared_harness_once() {
    let mut reads = 0;
    let (_, contracts) = check(MANIFEST, LOCK, |file| {
        assert_eq!(file.to_str(), Some("src/verification.rs"));
        reads += 1;
        Ok(SOURCE.into())
    })
    .unwrap();
    assert_eq!(reads, 1);
    assert_eq!(contracts["ADD-02"].covers, ["overflow reachable"]);
}

#[test]
fn rejects_changed_assertions_domains_and_covers() {
    for (old, new) in [
        ("assert_eq!(add(a, b), None)", "assert!(true)"),
        ("sum <= 255", "sum < 255"),
        ("kani::cover!(true, \"overflow reachable\");", ""),
    ] {
        let changed = SOURCE.replace(old, new);
        assert_ne!(changed, SOURCE);
        assert!(check(MANIFEST, LOCK, |_| Ok(changed.as_bytes().to_vec())).is_err());
    }
    assert!(
        check(
            &MANIFEST.replace("unwind = 1", "unwind = 2"),
            LOCK,
            |_| panic!()
        )
        .is_err()
    );
}

#[test]
fn rejects_incomplete_or_ambiguous_locks() {
    for (old, new) in [
        ("contracts.ADD-02", "contracts.EXTRA"),
        ("assertion =", "unknown ="),
        ("schema_version = 1", "schema_version = 2"),
        ("a and b are u8, widened sum > 255", " "),
        ("[\"overflow reachable\"]", "[]"),
        ("[\"overflow reachable\"]", "[\"same\",\"same\"]"),
        ("src/verification.rs", "../verification.rs"),
    ] {
        let changed = LOCK.replace(old, new);
        assert_ne!(changed, LOCK);
        assert!(check(MANIFEST, &changed, |_| Ok(SOURCE.into())).is_err());
    }
    assert!(check(MANIFEST, LOCK, |_| Err("unavailable".into())).is_err());
}
