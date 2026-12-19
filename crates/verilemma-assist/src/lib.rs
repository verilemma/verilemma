//! Isolated staging for optional proof assistance. Never grants a gate decision.
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::PathBuf;
use tempfile::TempDir;

mod proposal;
pub mod search;
pub use proposal::Proposal;

const FILE: &str = "helper.rs";

/// A single proposal in a fresh directory owned by the trusted caller.
/// Drop removes the directory. Never execute untrusted code in this process.
pub struct Scratch(TempDir);

impl Scratch {
    pub fn new() -> io::Result<Self> {
        tempfile::Builder::new()
            .prefix("verilemma-")
            .tempdir()
            .map(Self)
    }

    pub fn helper(&self) -> PathBuf {
        self.0.path().join(FILE)
    }

    /// Stage a generated helper once. Existing entries, including dangling links, are refused.
    pub fn stage(&self, name: &str, source: &str) -> io::Result<()> {
        if name != FILE || source.is_empty() || source.len() > 4096 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid scratch proposal",
            ));
        }
        let source = Proposal::parse(source)?.source();
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(self.helper())?;
        file.write_all(source.as_bytes())?;
        file.sync_all()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn exact_name_only_and_no_overwrite() {
        let scratch = Scratch::new().unwrap();
        let path = scratch.helper();
        for name in [
            "../helper.rs",
            "./helper.rs",
            "/helper.rs",
            "src/helper.rs",
            r"..\helper.rs",
            "Cargo.toml",
            "HELPER.RS",
            "helper.rs\0",
        ] {
            assert!(scratch.stage(name, "x + y").is_err());
        }
        assert!(scratch.stage(FILE, &"x".repeat(4097)).is_err());
        assert!(!path.exists());
        scratch.stage(FILE, "x + y").unwrap();
        assert!(scratch.stage(FILE, "x * y").is_err());
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "fn hint(x: u8, y: u8) -> u16 { u16::from(x) + u16::from(y) }\n"
        );
        drop(scratch);
        assert!(!path.exists());
    }

    #[cfg(unix)]
    #[test]
    fn refuses_existing_and_dangling_links() {
        let external = tempfile::tempdir().unwrap();
        let target = external.path().join("protected");
        for exists in [false, true] {
            if exists {
                fs::write(&target, "unchanged").unwrap();
            }
            let scratch = Scratch::new().unwrap();
            std::os::unix::fs::symlink(&target, scratch.helper()).unwrap();
            assert_eq!(
                scratch.stage(FILE, "x + y").unwrap_err().kind(),
                io::ErrorKind::AlreadyExists
            );
            assert_eq!(target.exists(), exists);
        }
        assert_eq!(fs::read_to_string(target).unwrap(), "unchanged");
    }
}
