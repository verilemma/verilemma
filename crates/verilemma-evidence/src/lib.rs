//! Deterministic SHA-256 identities for local verification inputs.
mod inputs;
mod source;
pub use inputs::Inputs;
pub use source::{Snapshot, fingerprint};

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

impl std::str::FromStr for Hash {
    type Err = &'static str;
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let hex = input.strip_prefix("sha256:").unwrap_or(input);
        if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("expected a 64-digit SHA-256 digest");
        }
        let mut raw = [0; 32];
        for (i, byte) in raw.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).map_err(|_| "invalid digest")?;
        }
        Ok(Self(raw))
    }
}
