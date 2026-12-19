use semver::Version;

#[cfg(unix)]
pub fn run(expected: Option<Version>) -> Result<(), String> {
    use verilemma::backend::{Executor, Invocation, ProcessStatus};
    use verilemma::executor::LocalExecutor;

    let invocation = Invocation {
        executable: std::env::var_os("CARGO")
            .unwrap_or_else(|| "cargo".into())
            .into(),
        args: vec!["kani".into(), "--version".into()],
    };
    let result =
        LocalExecutor::new(std::time::Duration::from_secs(10), 64 * 1024).execute(&invocation);
    match result.status {
        ProcessStatus::Exited(0) => {}
        ProcessStatus::SpawnFailed => {
            return Err(format!(
                "cannot launch Cargo at {}: {}",
                invocation.executable.display(),
                String::from_utf8_lossy(&result.stderr)
            ));
        }
        status => {
            return Err(format!(
                "Kani unavailable: cargo kani --version failed ({status:?}). Check the cargo-kani installation. {}",
                String::from_utf8_lossy(&result.stderr)
                    .lines()
                    .next()
                    .unwrap_or_default()
            ));
        }
    }
    let version = parse_version(&result.stdout)?;
    if let Some(required) = &expected
        && *required != version
    {
        return Err(format!(
            "Kani version mismatch: expected {required}, found {version}"
        ));
    }
    println!(
        "Kani {version} ({})",
        if expected.is_some() {
            "requested version matched"
        } else {
            "version probe only"
        }
    );
    Ok(())
}

#[cfg(not(unix))]
pub fn run(_: Option<Version>) -> Result<(), String> {
    Err("the Kani probe requires a Unix executor".into())
}

#[cfg(unix)]
fn parse_version(bytes: &[u8]) -> Result<Version, String> {
    let output = std::str::from_utf8(bytes).map_err(|_| "Kani version output is not UTF-8")?;
    let words: Vec<_> = output.split_whitespace().collect();
    let raw = match words.as_slice() {
        [
            "Kani",
            "Rust",
            "Verifier",
            version,
            "(cargo",
            "plugin)",
            "CBMC",
            cbmc,
        ] if Version::parse(cbmc).is_ok() => version,
        ["kani" | "cargo-kani" | "kani-verifier" | "Kani", version] => version,
        _ => return Err("unrecognized cargo kani --version output".into()),
    };
    Version::parse(raw).map_err(|e| format!("invalid Kani version: {e}"))
}
