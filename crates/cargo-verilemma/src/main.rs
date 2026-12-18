mod init;

use clap::{Parser, Subcommand};
use std::{env, fs, path::PathBuf, process::ExitCode};
use verilemma_core::Backend;

#[derive(Parser)]
#[command(
    name = "cargo verilemma",
    bin_name = "cargo verilemma",
    version,
    about = "Inspect verification declarations without running a verifier"
)]
struct Cli {
    #[arg(long, global = true, default_value = "verilemma.toml")]
    manifest_path: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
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
    },
}

fn run(cli: Cli) -> Result<(), String> {
    let path = cli.manifest_path;
    let load = || {
        let input = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;

        verilemma_config::parse(&input).map_err(|e| format!("{}: {e}", path.display()))
    };
    match cli.command {
        Command::Init => return init::create(&path),
        Command::List { .. } => {
            let registry = load()?;
            for p in registry.properties() {
                println!("{}  {}", p.id, p.claim);
            }
        }
        Command::Plan { profile } => {
            let registry = load()?;
            let plan = registry.plan(&profile)?;
            println!("Profile {profile} (plan only, no verification performed)");
            for p in plan {
                let Backend::Kani { unwind } = p.backend;
                println!(
                    "{}  {}  {} -> {}  kani unwind={unwind}",
                    p.id, p.package, p.item, p.entry
                );
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    // Cargo passes the subcommand name as the first argument.
    let mut args = env::args_os().skip(1).peekable();
    args.next_if(|arg| arg == "verilemma");
    let cli = Cli::parse_from(std::iter::once("cargo-verilemma".into()).chain(args));
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(4)
        }
    }
}
