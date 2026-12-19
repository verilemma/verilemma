//! Check only the fixed arithmetic experiment. No arbitrary project verification.
use std::{env, fs};
use verilemma::kani::{Export, Obligation, Observation, Site};

fn main() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [target, case, status, file] = args.as_slice() else {
        return Err("expected TARGET CASE EXIT REPORT".into());
    };
    let (assertion, cover, expected) = match case.as_str() {
        "exact_sum" => (
            Site {
                line: 9,
                description: "assertion failed: add(a, b).map(u16::from) == Some(sum)",
            },
            Some(Site {
                line: 8,
                description: "maximum representable sum",
            }),
            Observation::VerifiedWithinInvocation,
        ),
        "overflow" => (
            Site {
                line: 18,
                description: "assertion failed: add(a, b) == None",
            },
            Some(Site {
                line: 17,
                description: "overflow reachable",
            }),
            Observation::VerifiedWithinInvocation,
        ),
        "negative_control" => (
            Site {
                line: 24,
                description: "\"VL_EXPECTED_OVERFLOW_FAILURE\"",
            },
            None,
            Observation::Counterexample,
        ),
        _ => return Err("unsupported fixture".into()),
    };
    let obligation = Obligation {
        target,
        crate_name: "minimal_arithmetic",
        entry: &format!("verification::{case}"),
        file: "src/verification.rs",
        assertion,
        cover,
    };
    let report = Export::decode(&fs::read(file).map_err(|e| e.to_string())?)?;
    let observed = report.observe(
        &obligation,
        status.parse().map_err(|_| "invalid exit code")?,
    )?;
    if observed != expected {
        return Err(format!("{case}: unexpected {observed:?}"));
    }
    println!("{case}: {observed:?}");
    Ok(())
}
