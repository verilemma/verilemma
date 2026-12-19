use serde_json::{Value, json};
use verilemma::kani::{Export, Obligation, Observation, Site};

fn load(case: &str) -> Vec<u8> {
    std::fs::read(format!("../../tests/fixtures/kani/0.68.0/{case}.stdout")).unwrap()
}

fn overflow() -> Obligation<'static> {
    Obligation {
        target: "aarch64-apple-darwin",
        crate_name: "minimal_arithmetic",
        entry: "verification::overflow",
        file: "src/verification.rs",
        assertion: Site {
            line: 18,
            description: "assertion failed: add(a, b) == None",
        },
        cover: Some(Site {
            line: 17,
            description: "overflow reachable",
        }),
    }
}

#[test]
fn differentiates_real_timeout_unwind_and_vacuity() {
    let report = |case| Export::decode(&load(case)).unwrap();
    assert_eq!(
        report("overflow").observe(&overflow(), 0),
        Ok(Observation::VerifiedWithinInvocation)
    );
    assert_eq!(
        report("timeout").observe(&overflow(), 1),
        Ok(Observation::Timeout)
    );
    let unwind = Obligation {
        entry: "verification::insufficient_unwind",
        ..overflow()
    };
    assert_eq!(
        report("insufficient_unwind").observe(&unwind, 1),
        Ok(Observation::IncompleteUnwinding)
    );
    let impossible = Obligation {
        entry: "verification::unreachable_cover",
        assertion: Site {
            line: 26,
            description: "assertion failed: add(a, 0).is_some()",
        },
        cover: Some(Site {
            line: 25,
            description: "VL_IMPOSSIBLE",
        }),
        ..overflow()
    };
    assert_eq!(
        report("unreachable_cover").observe(&impossible, 0),
        Ok(Observation::UnreachableCover)
    );
}

#[test]
fn rejects_different_target_exit_and_harness() {
    let report = Export::decode(&load("overflow")).unwrap();
    assert!(report.observe(&overflow(), 1).is_err());
    assert!(
        report
            .observe(
                &Obligation {
                    target: "x86_64-unknown-linux-gnu",
                    ..overflow()
                },
                0
            )
            .is_err()
    );
    assert!(
        report
            .observe(
                &Obligation {
                    entry: "verification::exact_sum",
                    ..overflow()
                },
                0
            )
            .is_err()
    );
}

#[test]
fn rejects_changed_assertion_and_cover_sites() {
    for (index, key, value) in [
        (3, "description", "true"),
        (3, "function", "other"),
        (2, "description", "another cover"),
        (2, "location/line", "19"),
    ] {
        let mut doc: Value = serde_json::from_slice(&load("overflow")).unwrap();
        *doc.pointer_mut(&format!(
            "/verification_results/results/0/checks/{index}/{key}"
        ))
        .unwrap() = json!(value);
        let report = Export::decode(&serde_json::to_vec(&doc).unwrap()).unwrap();
        assert!(report.observe(&overflow(), 0).is_err());
    }
}

#[test]
fn checks_all_three_real_smoke_observations() {
    for (name, exit) in [
        ("exact_sum", "0"),
        ("overflow", "0"),
        ("negative_control", "1"),
    ] {
        let path = format!("../../tests/fixtures/kani/0.68.0/{name}.stdout");
        let run = std::process::Command::new(env!("CARGO"))
            .args([
                "run",
                "--locked",
                "--offline",
                "--quiet",
                "--example",
                "kani_smoke",
                "--",
            ])
            .args(["aarch64-apple-darwin", name, exit, &path])
            .output()
            .unwrap();
        assert!(run.status.success(), "{:?}", run.stderr);
    }
}
