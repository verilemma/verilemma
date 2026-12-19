//! Generate a synthetic negative observation for the report walkthrough.
use std::{io, path::Path};
use verilemma::backend::{Finding, Outcome, ProcessStatus};
use verilemma::evidence::{Hash, Inputs, Record, Run, Store};

fn main() -> io::Result<()> {
    let store = Store::open(Path::new("target/report-demo"))?;
    let run = Run {
        run_id: "synthetic-counterexample".into(),
        profile: "demo".into(),
        inputs: Inputs::capture(
            Hash::bytes(b"synthetic input"),
            b"demo",
            b"demo contract",
            [("fixture-generator", std::env::current_exe()?.as_path())],
        )?,
        records: vec![Record {
            status: ProcessStatus::Exited(1),
            finding: Finding {
                property_id: "DEMO-01".into(),
                entry: "demo::unchecked_sum".into(),
                outcome: Outcome::Counterexample,
            },
            domain: Some("two unsigned bytes".into()),
            unwind: 1,
            complete_unwinding: true,
            covers: vec!["overflow reachable".into()],
            assumptions: Vec::new(),
            stdout: store.put(b"synthetic example: 255 + 1 exceeds u8")?,
            stderr: store.put(b"")?,
        }],
    };
    println!("{}", store.save(&run)?);
    Ok(())
}
