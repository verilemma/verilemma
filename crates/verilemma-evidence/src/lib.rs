//! Deterministic SHA-256 identities for local verification inputs.
mod inputs;
mod source;
pub use inputs::Inputs;
pub use source::fingerprint;

use sha2::{Digest, Sha256};
use std::{fmt, fs::File, io, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Hash([u8; 32]);

impl Hash {
    pub fn bytes(data: &[u8]) -> Self {
        Self(Sha256::digest(data).into())
    }
    pub fn file(path: &Path) -> io::Result<Self> {
        if !path.symlink_metadata()?.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("expected regular file: {}", path.display()),
            ));
        }
        let mut hash = Sha256::new();
        io::copy(&mut File::open(path)?, &mut hash)?;
        Ok(Self(hash.finalize().into()))
    }
}

impl fmt::Display for Hash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in self.0 {
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

mod store;
pub use store::{Record, Run, Store};
