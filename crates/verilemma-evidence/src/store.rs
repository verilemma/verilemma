use crate::{Hash, Inputs};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};
use verilemma_backend::{Finding, ProcessStatus};

/// A single adapter observation. Missing checks remain explicit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    pub status: ProcessStatus,
    pub finding: Finding,
    #[serde(default)]
    pub domain: Option<String>,
    pub unwind: u32,
    pub complete_unwinding: bool,
    pub covers: Vec<String>,
    pub assumptions: Vec<String>,
    pub stdout: Hash,
    pub stderr: Hash,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    pub run_id: String,
    pub profile: String,
    pub inputs: Inputs,
    pub records: Vec<Record>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope<T> {
    version: u32,
    run: T,
}

/// A trusted directory of write-once objects named by SHA-256.
/// The expected root digest must be transported independently.
pub struct Store(PathBuf);

impl Store {
    pub fn open(root: &Path) -> io::Result<Self> {
        fs::create_dir_all(root)?;
        Self::existing(root)
    }

    pub fn existing(root: &Path) -> io::Result<Self> {
        if !root.symlink_metadata()?.is_dir() {
            return Err(io::Error::other("expected evidence directory"));
        }
        Ok(Self(root.to_owned()))
    }

    pub fn put(&self, bytes: &[u8]) -> io::Result<Hash> {
        let hash = Hash::bytes(bytes);
        let path = self.0.join(hash.to_string());
        match File::create_new(&path) {
            Ok(mut file) => {
                file.write_all(bytes)?;
                file.sync_all()?;
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                self.verify(hash)?;
            }
            Err(e) => return Err(e),
        }
        Ok(hash)
    }

    fn verify(&self, hash: Hash) -> io::Result<()> {
        if Hash::file(&self.0.join(hash.to_string()))? != hash {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("corrupt evidence object {hash}"),
            ));
        }
        Ok(())
    }

    pub fn read(&self, expected: Hash) -> io::Result<Vec<u8>> {
        let path = self.0.join(expected.to_string());
        if !path.symlink_metadata()?.is_file() {
            return Err(io::Error::other("expected regular evidence object"));
        }
        let bytes = fs::read(path)?;
        if Hash::bytes(&bytes) != expected {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "evidence digest mismatch",
            ));
        }
        Ok(bytes)
    }

    fn validate(&self, run: &Run) -> io::Result<()> {
        if run.run_id.trim().is_empty() || run.profile.trim().is_empty() || run.records.is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "incomplete run"));
        }
        for record in &run.records {
            self.verify(record.stdout)?;
            self.verify(record.stderr)?;
        }
        Ok(())
    }

    pub fn save(&self, run: &Run) -> io::Result<Hash> {
        self.validate(run)?;
        self.put(&serde_json::to_vec(&Envelope { version: 1, run })?)
    }

    pub fn load(&self, expected: Hash) -> io::Result<Run> {
        let envelope: Envelope<Run> = serde_json::from_slice(&self.read(expected)?)?;
        if envelope.version != 1 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unknown run schema",
            ));
        }
        self.validate(&envelope.run)?;
        Ok(envelope.run)
    }
}
