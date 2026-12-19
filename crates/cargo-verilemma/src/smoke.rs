use std::path::PathBuf;

#[cfg(unix)]
pub fn run(output: PathBuf, native: Option<PathBuf>) -> Result<(), String> {
    use std::{fs, path::Path, time::Duration};
    use verilemma::backend::{Executor, Invocation, ProcessStatus};
    use verilemma::executor::LocalExecutor;

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    if !root
        .canonicalize()
        .is_ok_and(|p| std::env::current_dir().is_ok_and(|cwd| cwd == p))
    {
        return Err("run kani-smoke from the trusted checkout used to build this CLI".into());
    }
    if output.try_exists().map_err(|e| e.to_string())? {
        return Err("kani-smoke requires a fresh output directory".into());
    }
    let script = if native.is_some() {
        "native.py"
    } else {
        "smoke.py"
    };
    let mut args = vec![
        "-B".into(),
        root.join("scripts/kani").join(script).into_os_string(),
        "--output".into(),
        output.clone().into_os_string(),
    ];
    if let Some(path) = native {
        eprintln!("Running the trusted fixture without Docker isolation.");
        args.extend(["--toolchain".into(), path.into_os_string()]);
    }
    let result =
        LocalExecutor::new(Duration::from_secs(2400), 16 * 1024 * 1024).execute(&Invocation {
            executable: "python3".into(),
            args,
        });
    print!("{}", String::from_utf8_lossy(&result.stdout));
    eprint!("{}", String::from_utf8_lossy(&result.stderr));
    if result.status != ProcessStatus::Exited(0) {
        return Err(format!("Kani experiment failed ({:?})", result.status));
    }
    let bytes =
        fs::read(output.join("summary.json")).map_err(|e| format!("missing Kani summary: {e}"))?;
    let summary: serde_json::Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if summary
        != serde_json::json!({
            "exact_sum": "successful", "overflow": "successful", "negative_control": "expected failure"
        })
    {
        return Err("unexpected Kani experiment results".into());
    }
    println!("Arithmetic experiment completed. No merge policy evaluated.");
    Ok(())
}

#[cfg(not(unix))]
pub fn run(_: PathBuf, _: Option<PathBuf>) -> Result<(), String> {
    Err("kani-smoke requires Unix".into())
}
