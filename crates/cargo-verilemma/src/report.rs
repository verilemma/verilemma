mod sarif;
use std::path::Path;
use verilemma::evidence::{Hash, Run, Store};

#[derive(Clone, clap::ValueEnum)]
pub enum Format {
    Text,
    Json,
    Sarif,
}

#[derive(serde::Serialize)]
struct Report<'a> {
    schema_version: u32,
    evidence_sha256: String,
    policy_evaluated: bool,
    run: &'a Run,
}

pub fn show(root: &Path, id: Hash, format: Format) -> Result<(), String> {
    let store = Store::existing(root).map_err(|e| e.to_string())?;
    let run = store
        .load(id)
        .map_err(|e| format!("cannot read evidence {id}: {e}"))?;
    match format {
        Format::Sarif => println!("{}", sarif::render(&store, id, &run)?),
        Format::Json => {
            let report = Report {
                schema_version: 1,
                evidence_sha256: id.to_string(),
                policy_evaluated: false,
                run: &run,
            };
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
        }
        Format::Text => {
            println!("Recorded observations (policy not evaluated)");
            println!(
                "Run {:?}  profile {:?}  sha256:{id}",
                run.run_id, run.profile
            );
            for r in &run.records {
                println!(
                    "{:?}  {:?}  {:?}  process={:?}",
                    r.finding.property_id, r.finding.entry, r.finding.outcome, r.status
                );
                println!(
                    "  domain={:?}  unwind={}  complete={}",
                    r.domain.as_deref().unwrap_or("unspecified"),
                    r.unwind,
                    r.complete_unwinding
                );
                println!("  covers={:?}  assumptions={:?}", r.covers, r.assumptions);
            }
        }
    }
    Ok(())
}
