//! Decode Kani 0.68.0 single-harness JSON. Decoding is not an acceptance decision.
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Export {
    metadata: Metadata,
    project: Project,
    tools: Tools,
    harness_metadata: [Harness; 1],
    error_details: [Errors; 1],
    property_details: [Properties; 1],
    cbmc: [Cbmc; 1],
    verification_results: Results,
    coverage: Value,
}

#[derive(Deserialize, Debug)]
struct Metadata {
    version: String,
    kani_version: String,
    target: String,
    build_mode: String,
}
#[derive(Deserialize, Debug)]
struct Project {
    crate_name: [String; 1],
}
#[derive(Deserialize, Debug)]
struct Tools {
    kani: String,
    cbmc: String,
    rustc: String,
}
#[derive(Deserialize, Debug)]
struct Harness {
    pretty_name: String,
    crate_name: String,
    source: Source,
    attributes: Attributes,
    is_automatically_generated: bool,
}
#[derive(Deserialize, Debug)]
struct Source {
    file: String,
    start_line: u32,
    end_line: u32,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Attributes {
    kind: String,
    should_panic: bool,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Errors {
    harness_id: String,
    has_errors: bool,
    exit_status: Option<String>,
    error_type: Option<String>,
    failed_properties_type: Option<String>,
}
#[derive(Deserialize, Debug)]
struct Properties {
    harness_id: String,
    property_details: Value,
}
#[derive(Deserialize, Debug)]
struct Cbmc {
    harness_id: String,
    cbmc_metadata: Value,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Results {
    summary: Summary,
    results: [ResultRow; 1],
}
#[derive(Deserialize, Debug)]
struct Summary {
    total_harnesses: u32,
    executed: u32,
    status: String,
    successful: u32,
    failed: u32,
}
#[derive(Deserialize, Debug)]
struct ResultRow {
    harness_id: String,
    status: String,
    checks: Vec<Check>,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
struct Check {
    id: u32,
    function: String,
    status: String,
    description: String,
    category: String,
    location: Location,
}
#[derive(Deserialize, Debug)]
struct Location {
    file: String,
    line: String,
}

impl Export {
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        let export: Self =
            serde_json::from_slice(bytes).map_err(|e| format!("invalid Kani JSON: {e}"))?;
        export.check_format()?;
        Ok(export)
    }

    fn check_format(&self) -> Result<(), String> {
        let m = &self.metadata;
        if m.version != "1.0"
            || m.kani_version != "0.68.0"
            || self.tools.kani != m.kani_version
            || self.tools.rustc != "rustc 1.100.0-nightly (8925ea358 2026-08-20)"
            || self.tools.cbmc.split_whitespace().next() != Some("6.11.0")
            || self.cbmc[0].cbmc_metadata["version"] != "6.11.0"
            || m.build_mode != "release"
            || !matches!(
                m.target.as_str(),
                "aarch64-apple-darwin" | "x86_64-unknown-linux-gnu"
            )
            || self.coverage["enabled"] != false
        {
            return Err("unsupported export or toolchain".into());
        }
        let h = &self.harness_metadata[0];
        let r = &self.verification_results.results[0];
        let e = &self.error_details[0];
        let totals = &self.verification_results.summary;
        if h.pretty_name.is_empty()
            || h.crate_name != self.project.crate_name[0]
            || h.crate_name.is_empty()
            || h.attributes.kind != "Proof"
            || h.attributes.should_panic
            || h.is_automatically_generated
            || h.source.file.is_empty()
            || h.source.start_line == 0
            || h.source.end_line < h.source.start_line
            || [
                &r.harness_id,
                &e.harness_id,
                &self.property_details[0].harness_id,
                &self.cbmc[0].harness_id,
            ]
            .iter()
            .any(|id| **id != h.pretty_name)
        {
            return Err("inconsistent harness identity or attributes".into());
        }
        let failed = r.status == "Failure";
        if !matches!(r.status.as_str(), "Success" | "Failure")
            || totals.status != "completed"
            || totals.executed != 1
            || totals.total_harnesses != 1
            || totals.failed != u32::from(failed)
            || totals.successful != u32::from(!failed)
            || e.has_errors != failed
            || (!failed
                && (e.exit_status.is_some()
                    || e.error_type.is_some()
                    || e.failed_properties_type.is_some()))
        {
            return Err("inconsistent verification summary".into());
        }
        let details = &self.property_details[0].property_details;
        if failed
            && e.exit_status.as_deref() == Some("timeout")
            && r.checks.is_empty()
            && details["error"].is_string()
        {
            return Ok(());
        }
        if r.checks.is_empty() || (failed && e.exit_status.as_deref() != Some("properties_failed"))
        {
            return Err("missing checks or unsupported failure".into());
        }
        let mut ids = BTreeSet::new();
        let (mut passed, mut failures, mut undetermined, mut satisfied, mut impossible) =
            (0usize, 0usize, 0usize, 0usize, 0usize);
        for c in &r.checks {
            if !ids.insert(c.id)
                || c.id == 0
                || c.function.is_empty()
                || c.description.is_empty()
                || c.location.file.is_empty()
                || c.location.line.parse::<u32>().unwrap_or(0) == 0
            {
                return Err("invalid or duplicate check".into());
            }
            match (c.category.as_str(), c.status.as_str()) {
                ("cover", "Satisfied") => satisfied += 1,
                ("cover", "Unsatisfiable") => impossible += 1,
                (
                    "assertion"
                    | "unwind"
                    | "pointer_dereference"
                    | "arithmetic_overflow"
                    | "unreachable",
                    status,
                ) => match status {
                    "Success" => passed += 1,
                    "Failure" => failures += 1,
                    "Undetermined" => undetermined += 1,
                    _ => return Err("unknown property status".into()),
                },
                _ => return Err("unsupported check category or status".into()),
            }
        }
        if failed != (failures > 0)
            || *details
                != serde_json::json!({
                    "total_properties":r.checks.len(),"passed":passed,"failed":failures,
                    "undetermined":undetermined,"satisfied":satisfied,"unsatisfiable":impossible,
                    "unreachable":0,"solver_error":0,"covered":0,"uncovered":0
                })
        {
            return Err("inconsistent property counts".into());
        }
        Ok(())
    }
}

/// Expectations supplied independently of the observed export.
pub struct Obligation<'a> {
    pub target: &'a str,
    pub crate_name: &'a str,
    pub entry: &'a str,
    pub file: &'a str,
    pub assertion: Site<'a>,
    pub cover: Option<Site<'a>>,
}

pub struct Site<'a> {
    pub line: u32,
    pub description: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Observation {
    VerifiedWithinInvocation,
    Counterexample,
    IncompleteUnwinding,
    UnreachableCover,
    Timeout,
}

impl Export {
    /// The runner must independently pin the invocation and enable unwind checks.
    /// The JSON alone cannot prove which flags were used.
    pub fn observe(&self, expected: &Obligation<'_>, exit: i32) -> Result<Observation, String> {
        let h = &self.harness_metadata[0];
        let row = &self.verification_results.results[0];
        let error = &self.error_details[0];
        if self.metadata.target != expected.target
            || h.crate_name != expected.crate_name
            || h.pretty_name != expected.entry
            || h.source.file != expected.file
            || exit != i32::from(error.has_errors)
        {
            return Err("target, harness or process exit mismatch".into());
        }
        if error.exit_status.as_deref() == Some("timeout") {
            return Ok(Observation::Timeout);
        }
        if row
            .checks
            .iter()
            .any(|c| c.category == "unwind" && c.status != "Success")
        {
            return Ok(Observation::IncompleteUnwinding);
        }
        if row.checks.iter().any(|c| c.status == "Undetermined") {
            return Err("undetermined check".into());
        }
        let at = |c: &Check, s: &Site<'_>| {
            c.function == expected.entry
                && c.location.file == expected.file
                && (h.source.start_line..=h.source.end_line).contains(&s.line)
                && c.location.line == s.line.to_string()
                && c.description == s.description
        };
        let mut assertions = row
            .checks
            .iter()
            .filter(|c| c.category == "assertion" && at(c, &expected.assertion));
        let assertion = assertions.next().ok_or("missing required assertion")?;
        if assertions.next().is_some() {
            return Err("duplicate required assertion".into());
        }
        let mut covers = row.checks.iter().filter(|c| c.category == "cover");
        match (expected.cover.as_ref(), covers.next(), covers.next()) {
            (Some(site), Some(c), None) if at(c, site) => {
                if c.status != "Satisfied" {
                    return Ok(Observation::UnreachableCover);
                }
            }
            (None, None, None) => {}
            _ => return Err("required cover mismatch".into()),
        }
        if error.has_errors {
            if error.error_type.as_deref() == Some("assertion_failure")
                && assertion.status == "Failure"
                && row.checks.iter().filter(|c| c.status == "Failure").count() == 1
            {
                return Ok(Observation::Counterexample);
            }
            return Err("failure is not the expected assertion".into());
        }
        Ok(Observation::VerifiedWithinInvocation)
    }
}

mod collect;
pub use collect::collect;

impl Export {
    /// Return a diagnostic location without opening any paths from the export.
    /// Prefer a failed harness assertion over the harness declaration.
    pub fn diagnostic_site(&self, entry: &str) -> Result<(&str, u32), String> {
        let h = &self.harness_metadata[0];
        if h.pretty_name != entry {
            return Err("diagnostic harness mismatch".into());
        }
        let source = &h.source;
        for check in &self.verification_results.results[0].checks {
            if check.function == entry && check.category == "assertion" && check.status == "Failure"
            {
                let line = check
                    .location
                    .line
                    .parse::<u32>()
                    .map_err(|e| e.to_string())?;
                if check.location.file != source.file
                    || !(source.start_line..=source.end_line).contains(&line)
                {
                    return Err("failed assertion outside harness".into());
                }
                return Ok((&source.file, line));
            }
        }
        Ok((&source.file, source.start_line))
    }
}
