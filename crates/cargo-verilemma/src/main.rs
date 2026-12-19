mod check;
mod doctor;
mod init;
mod report;
mod smoke;

use clap::{Parser, Subcommand};
use std::{env, fs, path::PathBuf, process::ExitCode};
use verilemma::core::Backend;

#[derive(Parser)]
#[command(
    name = "cargo verilemma",
    bin_name = "cargo verilemma",
    version,
    about = "Plan Rust verification and inspect local tooling"
)]
struct Cli {
    #[arg(long, global = true, default_value = "verilemma.toml")]
    manifest_path: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Execute reviewed obligations through an independently pinned worker.
    Check(check::Options),
    /// Revalidate a trusted run digest against current inputs and raw reports.
    Gate {
        #[command(flatten)]
        options: check::Options,
        #[arg(long)]
        run: verilemma::evidence::Hash,
    },
    /// Run the fixed arithmetic Kani experiment in Docker from a trusted checkout.
    KaniSmoke {
        /// Fresh directory for the raw reports and diagnostics.
        #[arg(long)]
        output: PathBuf,
        /// Opt into unsandboxed macOS arm64 execution with a provisioned toolchain.
        #[arg(long)]
        native_toolchain: Option<PathBuf>,
    },
    /// Inspect recorded observations without making a verification decision.
    Report {
        #[arg(long)]
        store: PathBuf,
        #[arg(long)]
        run: verilemma::evidence::Hash,
        #[arg(long, value_enum, default_value = "text")]
        format: report::Format,
    },
    /// Hash the workspace tree and requested planning configuration.
    Fingerprint {
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[arg(long, default_value = "ci")]
        profile: String,
    },
    /// Probe the local Kani version without loading a project manifest.
    Doctor {
        /// Require an exact semantic version, including any build metadata.
        #[arg(long)]
        expect_kani: Option<semver::Version>,
    },
    /// Create a starter manifest without overwriting an existing file.
    Init,
    /// Show every declared property.
    List {
        #[arg(long)]
        properties: bool,
    },
    /// Resolve required properties in stable ID order. No verification is performed.
    Plan {
        #[arg(long, default_value = "ci")]
        profile: String,
        /// Compare all declarations and harness files to a trusted contract lock.
        #[arg(long)]
        contracts: Option<PathBuf>,
        /// Resolve crate roots against this trusted Cargo.toml using frozen metadata.
        #[arg(long)]
        cargo_manifest_path: Option<PathBuf>,
    },
}

fn run(cli: Cli) -> Result<(), check::Failure> {
    match cli.command {
        Command::Check(opts) => check::run(&cli.manifest_path, opts, None),
        Command::Gate { options, run } => check::run(&cli.manifest_path, options, Some(run)),
        _ => local(cli).map_err(check::Failure::Invalid),
    }
}

fn local(cli: Cli) -> Result<(), String> {
    let path = cli.manifest_path;
    let read_manifest =
        || fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()));
    let load = || {
        let input = read_manifest()?;

        verilemma::config::parse(&input).map_err(|e| format!("{}: {e}", path.display()))
    };
    match cli.command {
        Command::Check(_) | Command::Gate { .. } => unreachable!(),
        Command::KaniSmoke {
            output,
            native_toolchain,
        } => {
            return smoke::run(output, native_toolchain);
        }
        Command::Report { store, run, format } => return report::show(&store, run, format),
        Command::Fingerprint { root, profile } => {
            let input = read_manifest()?;
            let registry = verilemma::config::parse(&input).map_err(|e| e.to_string())?;
            let _plan = registry.plan(&profile)?;
            let digest = verilemma::evidence::fingerprint(&root, input.as_bytes(), &profile)
                .map_err(|e| format!("{}: {e}", root.display()))?;
            println!("sha256:{digest}");
        }
        Command::Doctor { expect_kani } => return doctor::run(expect_kani),
        Command::Init => return init::create(&path),
        Command::List { .. } => {
            let registry = load()?;
            for p in registry.properties() {
                println!("{}  {}", p.id, p.claim);
            }
        }
        Command::Plan {
            profile,
            contracts,
            cargo_manifest_path,
        } => {
            let (registry, bindings) = if let Some(lock_path) = contracts {
                let lock = fs::read_to_string(&lock_path)
                    .map_err(|e| format!("{}: {e}", lock_path.display()))?;
                let root = path.canonicalize().map_err(|e| e.to_string())?;
                let root = root.parent().ok_or("missing manifest directory")?;
                let (registry, bindings) =
                    verilemma::config::contracts::check(&read_manifest()?, &lock, |file| {
                        let source = root
                            .join(file)
                            .canonicalize()
                            .map_err(|e| format!("{}: {e}", file.display()))?;
                        if !source.starts_with(root) || !source.is_file() {
                            return Err(format!("invalid harness file: {}", file.display()));
                        }
                        fs::read(source).map_err(|e| e.to_string())
                    })?;
                (registry, Some(bindings))
            } else {
                (load()?, None)
            };
            let plan = registry.plan(&profile)?;
            let targets = cargo_manifest_path
                .map(|path| verilemma::workspace::discover(&path, &registry, &profile))
                .transpose()?;
            println!("Profile {profile} (plan only, no verification performed)");
            if let Some(w) = &registry.settings().workspace {
                println!(
                    "Target {}  packages={}  features={}  all_features={}",
                    w.target,
                    w.packages.join(","),
                    w.features.join(","),
                    w.all_features
                );
            }
            if let Some(k) = &registry.settings().kani {
                println!(
                    "Requested Kani limits: {}s  {} MiB  {} jobs",
                    k.timeout_secs, k.max_memory_mib, k.jobs
                );
            }
            for p in plan {
                let Backend::Kani { unwind } = p.backend;
                println!(
                    "{}  {}  {} -> {}  kani unwind={unwind}",
                    p.id, p.package, p.item, p.entry
                );
                if let Some(resolved) = &targets {
                    let target = &resolved[&p.id];
                    println!(
                        "  Cargo target: {} ({})",
                        target.name,
                        target.source.display()
                    );
                }
                if let Some(contracts) = &bindings {
                    let c = &contracts[&p.id];
                    println!(
                        "  assertion: {}\n  domain: {}\n  required covers: {}",
                        c.assertion,
                        c.domain,
                        c.covers.join(", ")
                    );
                }
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    // Cargo passes the subcommand name as the first argument.
    let mut args = env::args_os().skip(1).peekable();
    args.next_if(|arg| arg == "verilemma");
    let cli = match Cli::try_parse_from(std::iter::once("cargo-verilemma".into()).chain(args)) {
        Ok(cli) => cli,
        Err(e) => {
            let _ = e.print();
            return if e.use_stderr() {
                ExitCode::from(4)
            } else {
                ExitCode::SUCCESS
            };
        }
    };
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(e.code())
        }
    }
}
