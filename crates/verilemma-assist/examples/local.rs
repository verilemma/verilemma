//! Opt-in enumerative synthesis from examples. No model, network or project access.
use std::{process::Command, time::Duration};
use verilemma_assist::{
    Proposal, Scratch,
    search::{Limits, Outcome, search},
};

fn sample(p: Proposal, x: u16, y: u16) -> u16 {
    match p {
        Proposal::Add => x + y,
        Proposal::Multiply => x * y,
        Proposal::And => x & y,
        Proposal::Or => x | y,
        Proposal::Xor => x ^ y,
    }
}

const OPTIONS: [&str; 5] = ["x + y", "x * y", "x & y", "x | y", "x ^ y"];

fn main() {
    assert_eq!(std::env::args().nth(1).as_deref(), Some("--local"));
    // Expected values for (3,5) and (255,2). The independent oracle uses neither.
    for (task, expected) in [
        ("sum", [8, 257]),
        ("product", [15, 510]),
        ("common", [1, 2]),
        ("union", [7, 255]),
        ("different", [6, 253]),
    ] {
        let mut provider = OPTIONS.into_iter();
        let mut attempts = 0;
        let result = search(
            Limits {
                attempts: 5,
                same_error: 5,
                elapsed: Duration::from_secs(1),
            },
            || provider.next().map(String::from),
            |p| {
                attempts += 1;
                if [sample(p, 3, 5), sample(p, 255, 2)] == expected {
                    Ok(())
                } else {
                    Err(1)
                }
            },
        );
        let Outcome::Suggested(p) = result else {
            panic!("{task}: {result:?}")
        };
        let expression = OPTIONS
            .into_iter()
            .find(|s| Proposal::parse(s).unwrap() == p)
            .unwrap();
        let scratch = Scratch::new().unwrap();
        scratch.stage("helper.rs", expression).unwrap();
        let helper = scratch.helper();
        let dir = helper.parent().unwrap();
        std::fs::write(dir.join("oracle.rs"), include_str!("support/oracle.rs")).unwrap();
        assert!(
            Command::new("rustc")
                .current_dir(dir)
                .args(["--edition", "2024", "oracle.rs", "-o", "check"])
                .status()
                .unwrap()
                .success()
        );
        let other = if task == "sum" { "product" } else { "sum" };
        let negative = Command::new(dir.join("check")).arg(other).output().unwrap();
        assert_eq!(negative.status.code(), Some(101));
        assert!(String::from_utf8_lossy(&negative.stderr).contains("assertion"));
        for _ in 0..2 {
            assert!(
                Command::new(dir.join("check"))
                    .arg(task)
                    .status()
                    .unwrap()
                    .success()
            );
        }
        println!(
            "{task} {p:?} attempts={attempts} rejected={} independent=2x65536",
            attempts - 1
        );
    }
}
