//! Render stored diagnostics without making a gate decision.
use serde_json::{Value, json};
use verilemma::backend::{Outcome, ProcessStatus};
use verilemma::evidence::{Hash, Record, Run, Store};
use verilemma::kani::Export;

fn location(raw: &[u8], entry: &str) -> Result<Option<Value>, String> {
    // Synthetic and interrupted runs can have no structured backend export.
    if !raw.trim_ascii_start().starts_with(b"{") {
        return Ok(None);
    }
    let export = Export::decode(raw)?;
    let (path, line) = export.diagnostic_site(entry)?;
    // Emit only portable relative Rust file URIs. Never resolve a backend path.
    if !path.ends_with(".rs")
        || path.split('/').any(|part| {
            part.is_empty()
                || part.ends_with('.')
                || !part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
        })
    {
        return Err("unsafe SARIF source location".into());
    }
    Ok(Some(json!({"physicalLocation":{
        "artifactLocation":{"uri":path},"region":{"startLine":line}
    }})))
}

fn result(store: &Store, r: &Record) -> Result<Value, String> {
    let (kind, level, message) = match (r.finding.outcome, r.status) {
        (Outcome::Counterexample, ProcessStatus::Exited(_)) => {
            ("fail", "error", "The verifier reported a counterexample.")
        }
        (Outcome::Passed, ProcessStatus::Exited(0)) if r.complete_unwinding => (
            "pass",
            "none",
            "The recorded bounded verification completed successfully.",
        ),
        _ => (
            "review",
            "warning",
            "Verification was incomplete or inconclusive.",
        ),
    };
    let mut result = json!({
        "ruleId":r.finding.property_id,
        "kind":kind,"level":level,"message":{"text":message},
        "properties":{"harness":r.finding.entry,"outcome":r.finding.outcome,
            "process":r.status,"domain":r.domain,"unwind":r.unwind,
            "completeUnwinding":r.complete_unwinding,"covers":r.covers,"assumptions":r.assumptions}
    });
    if matches!(r.status, ProcessStatus::Exited(_)) {
        let raw = store.read(r.stdout).map_err(|e| e.to_string())?;
        if let Some(site) = location(&raw, &r.finding.entry)? {
            result["locations"] = json!([site]);
        }
    }
    Ok(result)
}

pub(super) fn render(store: &Store, id: Hash, run: &Run) -> Result<String, String> {
    let results = run
        .records
        .iter()
        .map(|r| result(store, r))
        .collect::<Result<Vec<_>, _>>()?;
    let doc = json!({
        "$schema":"https://json.schemastore.org/sarif-2.1.0.json",
        "version":"2.1.0",
        "runs":[{
            "tool":{"driver":{"name":"Verilemma","version":env!("CARGO_PKG_VERSION")}},
            "properties":{"policyEvaluated":false,"evidenceSha256":id.to_string(),
                "profile":run.profile,"runId":run.run_id},
            "results":results
        }]
    });
    serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())
}
