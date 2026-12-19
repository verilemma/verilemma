use std::{
    fs, io,
    path::{Path, PathBuf},
};
use verilemma::backend::{Execution, Outcome, ProcessStatus};
use verilemma::config::contracts;
use verilemma::core::{Backend, Property, settings::Settings};
use verilemma::evidence::{Hash, Inputs, Run, Snapshot, Store};
use verilemma::policy::{Rejection, Review, reconcile};

#[derive(clap::Args)]
pub struct Options {
    /// Independently reviewed contract lock.
    #[arg(long)]
    contracts: PathBuf,
    #[arg(long, default_value = "ci")]
    profile: String,
    /// Trusted evidence directory outside the source tree.
    #[arg(long)]
    store: PathBuf,
    /// Unique coordinator-issued ID shared by check and gate.
    #[arg(long)]
    run_id: String,
    /// Trusted worker implementing the Kani single-harness protocol.
    #[arg(long)]
    worker: PathBuf,
    /// Expected worker digest from protected configuration.
    #[arg(long)]
    worker_sha256: Hash,
    /// Immutable local Docker image digest for the Linux worker.
    #[arg(long)]
    worker_image: Option<Hash>,
    #[arg(long, value_parser=["aarch64-apple-darwin","x86_64-unknown-linux-gnu"])]
    target: String,
}

#[derive(Debug, thiserror::Error)]
pub enum Failure {
    #[error("blocked: {0}")]
    Blocked(String),
    #[error("inconclusive: {0}")]
    Inconclusive(String),
    #[error("{0}")]
    Invalid(String),
    #[error("input or evidence error: {0}")]
    Io(#[from] io::Error),
    #[error("worker thread failed")]
    Thread,
    #[error("worker infrastructure failure: {0:?}")]
    Internal(ProcessStatus),
}

impl Failure {
    pub fn code(&self) -> u8 {
        match self {
            Self::Blocked(_) => 2,
            Self::Inconclusive(_) => 3,
            Self::Invalid(_) | Self::Io(_) => 4,
            Self::Internal(_) | Self::Thread => 5,
        }
    }
}

#[cfg(unix)]
fn execute(
    options: &Options,
    path: &Path,
    p: &Property,
    settings: &Settings,
) -> Result<Execution, Failure> {
    use verilemma::backend::{Executor, Invocation};
    use verilemma::executor::LocalExecutor;
    let Backend::Kani { unwind } = p.backend;
    let mut args = Vec::new();
    if let Some(image) = options.worker_image {
        args.push("--image".into());
        args.push(format!("sha256:{image}").into());
    }
    let mut deadline = 180;
    if let Some(limits) = &settings.kani {
        args.push("--limits".into());
        args.push(limits.timeout_secs.to_string().into());
        args.push(limits.max_memory_mib.to_string().into());
        // Allow Docker startup, forced termination and cleanup outside the solver budget.
        deadline = u64::from(limits.timeout_secs.get()) + 35;
    }
    if let Some(scope) = &settings.workspace {
        // Shift the snapshot argument so a legacy worker cannot silently ignore features.
        args.push("--workspace-v2".into());
        args.push(if scope.all_features {
            "*".into()
        } else {
            scope.features.join(",").into()
        });
    }
    args.extend([
        path.as_os_str().to_owned(),
        p.package.clone().into(),
        p.entry.clone().into(),
        unwind.to_string().into(),
        options.target.clone().into(),
    ]);
    let result = LocalExecutor::new(std::time::Duration::from_secs(deadline), 16 * 1024 * 1024)
        .execute(&Invocation {
            executable: options.worker.clone(),
            args,
        });
    match result.status {
        // The Linux worker wraps Kani in GNU timeout. A forced kill alone
        // cannot distinguish a timeout from a resource failure.
        ProcessStatus::Exited(124 | 137) if options.worker_image.is_some() => {
            Err(Failure::Inconclusive(format!(
                "{}: container interrupted ({:?})",
                p.id, result.status
            )))
        }
        ProcessStatus::Exited(code) if result.stdout.is_empty() => {
            let diagnostic = String::from_utf8_lossy(&result.stderr)
                .lines()
                .rev()
                .find(|line| !line.trim().is_empty())
                .unwrap_or("no worker diagnostics")
                .chars()
                .take(300)
                .flat_map(char::escape_default)
                .collect::<String>();
            Err(Failure::Invalid(format!(
                "{}: worker exited {code} without a report: {diagnostic}",
                p.id
            )))
        }
        ProcessStatus::CleanupFailed | ProcessStatus::StreamError => {
            Err(Failure::Internal(result.status))
        }
        ProcessStatus::SpawnFailed => Err(Failure::Invalid("cannot launch worker".into())),
        _ => Ok(result),
    }
}

#[cfg(not(unix))]
fn execute(_: &Options, _: &Path, _: &Property, _: &Settings) -> Result<Execution, Failure> {
    Err(Failure::Inconclusive("worker requires Unix".into()))
}

fn classify(reason: Rejection) -> Failure {
    let detail = format!("{reason:?}");
    match reason {
        Rejection::Finding(_, Outcome::Unknown | Outcome::Unsupported)
        | Rejection::Process(
            _,
            ProcessStatus::TimedOut
            | ProcessStatus::Cancelled
            | ProcessStatus::Terminated
            | ProcessStatus::ResourceLimit,
        ) => Failure::Inconclusive(detail),
        Rejection::StaleRun
        | Rejection::WrongProfile
        | Rejection::Inputs(_)
        | Rejection::Obligations(_) => Failure::Invalid(detail),
        _ => Failure::Blocked(detail),
    }
}

pub fn run(path: &Path, mut opts: Options, digest: Option<Hash>) -> Result<(), Failure> {
    use Failure::Invalid;
    let path = path.canonicalize()?;
    let root = path
        .parent()
        .ok_or_else(|| Invalid("missing manifest root".into()))?;
    opts.worker = opts.worker.canonicalize()?;
    if Hash::file(&opts.worker)? != opts.worker_sha256 || opts.worker.starts_with(root) {
        return Err(Invalid(
            "worker must match its pin and reside outside the project".into(),
        ));
    }
    let manifest = fs::read_to_string(&path)?;
    let lock = fs::read_to_string(&opts.contracts)?;
    let store = if digest.is_some() {
        Store::existing(&opts.store)?
    } else {
        Store::open(&opts.store)?
    };
    if opts.store.canonicalize()?.starts_with(root) {
        return Err(Invalid("store must reside outside the project".into()));
    }
    let tree = Snapshot::capture(root, manifest.as_bytes(), &opts.profile)?;
    let read = |file: &Path| fs::read(tree.path().join(file)).map_err(|e| e.to_string());
    let (registry, bindings) = contracts::check(&manifest, &lock, read).map_err(Invalid)?;
    let scope = registry.settings().workspace.as_ref();
    if scope.is_some_and(|w| w.target != opts.target) {
        return Err(Invalid(
            "workspace target differs from worker target".into(),
        ));
    }
    let settings = registry.settings();
    let jobs = if let Some(limits) = &settings.kani {
        if opts.worker_image.is_none() {
            return Err(Failure::Inconclusive(
                "Kani limits require the Linux image worker".into(),
            ));
        }
        if !(6..=4096).contains(&limits.max_memory_mib.get()) {
            return Err(Failure::Inconclusive(
                "Linux worker supports 6 to 4096 MiB per harness".into(),
            ));
        }
        let capacity = std::thread::available_parallelism().map_or(1, |n| n.get());
        capacity.min(limits.jobs.get() as usize)
    } else {
        1
    };
    let plan = registry
        .plan(&opts.profile)
        .map_err(Invalid)?
        .collect::<Vec<_>>();
    if plan.iter().any(|p| bindings[&p.id].kani.is_none()) {
        return Err(Invalid("missing reviewed Kani sites".into()));
    }
    let version = if scope.is_some() { 2 } else { 1 };
    let mut role = format!("kani-worker-v{version}:{}", opts.target);
    if let Some(image) = opts.worker_image {
        if opts.target != "x86_64-unknown-linux-gnu" {
            return Err(Invalid(
                "Docker worker requires the Linux x86-64 target".into(),
            ));
        }
        role.push_str(&format!(":sha256:{image}"));
    }
    let tools = [(role.as_str(), opts.worker.as_path())];
    let review = Review::prepare(
        &opts.run_id,
        &opts.profile,
        tree.digest(),
        &manifest,
        &lock,
        tools,
        read,
    )
    .map_err(Invalid)?;
    let digest = match digest {
        Some(id) => id,
        None => {
            let inputs =
                Inputs::capture(tree.digest(), manifest.as_bytes(), lock.as_bytes(), tools)?;
            let mut records = Vec::new();
            for batch in plan.chunks(jobs) {
                let executions = std::thread::scope(|group| {
                    let handles = batch
                        .iter()
                        .map(|p| {
                            std::thread::Builder::new()
                                .spawn_scoped(group, || execute(&opts, tree.path(), p, settings))
                        })
                        .collect::<io::Result<Vec<_>>>()?;
                    handles
                        .into_iter()
                        .map(|h| h.join().map_err(|_| Failure::Thread)?)
                        .collect::<Result<Vec<_>, Failure>>()
                })?;
                tree.verify(manifest.as_bytes(), &opts.profile)?;
                if Hash::file(&opts.worker)? != opts.worker_sha256 {
                    return Err(Invalid("worker changed during execution".into()));
                }
                // Commit streams serially in plan order, including identical stderr objects.
                for (p, execution) in batch.iter().zip(executions) {
                    store.put(&execution.stdout)?;
                    store.put(&execution.stderr)?;
                    records.push(
                        verilemma::kani::collect(p, &bindings[&p.id], &opts.target, &execution)
                            .map_err(Invalid)?,
                    );
                }
            }
            let id = store.save(&Run {
                run_id: opts.run_id.clone(),
                profile: opts.profile.clone(),
                inputs,
                records,
            })?;
            println!("run sha256:{id}");
            id
        }
    };
    let run = store.load(digest)?;
    let matched = reconcile(&registry, &opts.profile, &run.records)
        .map_err(|e| Invalid(format!("obligation mismatch: {e:?}")))?;
    for pair in matched {
        let r = pair.record;
        let execution = Execution {
            status: r.status,
            stdout: store.read(r.stdout)?,
            stderr: store.read(r.stderr)?,
        };
        let decoded = verilemma::kani::collect(
            pair.property,
            &bindings[&pair.property.id],
            &opts.target,
            &execution,
        )
        .map_err(Invalid)?;
        if decoded != *r {
            return Err(Invalid(format!(
                "{}: stored observation differs from raw output",
                pair.property.id
            )));
        }
    }
    review.evaluate(&run).map_err(|reason| {
        // Kani exits 1 for both counterexamples and incomplete proofs.
        if let Rejection::Process(id, ProcessStatus::Exited(1)) = &reason
            && let Some(record) = run.records.iter().find(|r| r.finding.property_id == *id)
        {
            return match record.finding.outcome {
                Outcome::Counterexample => Failure::Blocked(format!(
                    "{id}: counterexample in {} for {}",
                    record.finding.entry,
                    bindings[id].assertion.escape_default()
                )),
                Outcome::Unknown | Outcome::Unsupported => Failure::Inconclusive(id.clone()),
                Outcome::Passed => Invalid(format!("{id}: inconsistent successful finding")),
            };
        }
        classify(reason)
    })?;
    println!(
        "{} bounded obligations passed for profile {}",
        run.records.len(),
        opts.profile
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinguishes_policy_blocks_and_internal_errors() {
        assert_eq!(
            classify(Rejection::Finding("P".into(), Outcome::Counterexample)).code(),
            2
        );
        assert_eq!(Failure::Internal(ProcessStatus::CleanupFailed).code(), 5);
    }
}
