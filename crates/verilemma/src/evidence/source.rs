use super::Hash;
use sha2::{Digest, Sha256};
use std::{fs, io, path::Path};

const RESERVED: [&str; 3] = [".git", "target", ".local-history"];

// Length prefixes distinguish adjacent fields even when names contain separators.
fn field(hash: &mut Sha256, bytes: &[u8]) {
    hash.update((bytes.len() as u64).to_be_bytes());
    hash.update(bytes);
}

fn visit(root: &Path, dir: &Path, hash: &mut Sha256, copy: Option<&Path>) -> io::Result<()> {
    let mut entries = fs::read_dir(dir)?.collect::<io::Result<Vec<_>>>()?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let relative = path.strip_prefix(root).expect("directory entry below root");
        if relative
            .to_str()
            .is_some_and(|name| RESERVED.contains(&name))
        {
            continue;
        }
        let name = relative
            .to_str()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "non-UTF-8 input path"))?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            field(hash, b"dir");
            field(hash, name.as_bytes());
            if let Some(dest) = copy {
                fs::create_dir(dest.join(relative))?;
            }
            visit(root, &path, hash, copy)?;
        } else if kind.is_file() {
            field(hash, b"file");
            field(hash, name.as_bytes());
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                field(
                    hash,
                    &(entry.metadata()?.permissions().mode() & 0o111).to_be_bytes(),
                );
            }
            field(hash, &Hash::file(&path)?.0);
            if let Some(dest) = copy {
                fs::copy(&path, dest.join(relative))?;
            }
        } else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("unsupported input: {name}"),
            ));
        }
    }
    Ok(())
}

/// Hash a stable local tree and the exact planning input, including feature settings.
/// Source inputs must not live in reserved root directories.
pub fn fingerprint(root: &Path, manifest: &[u8], profile: &str) -> io::Result<Hash> {
    scan(root, manifest, profile, None)
}

fn scan(root: &Path, manifest: &[u8], profile: &str, copy: Option<&Path>) -> io::Result<Hash> {
    let root = root.canonicalize()?;
    let mut hash = Sha256::new();
    field(&mut hash, b"verilemma-source-v1");
    field(&mut hash, manifest);
    field(&mut hash, profile.as_bytes());
    visit(&root, &root, &mut hash, copy)?;
    Ok(Hash(hash.finalize().into()))
}

/// A disposable copy of a stable local tree. Isolation is the caller's responsibility.
pub struct Snapshot {
    dir: tempfile::TempDir,
    digest: Hash,
}

impl Snapshot {
    pub fn capture(root: &Path, manifest: &[u8], profile: &str) -> io::Result<Self> {
        let root = root.canonicalize()?;
        let dir = tempfile::tempdir()?;
        let dest = dir.path().canonicalize()?;
        if dest.starts_with(&root) {
            return Err(io::Error::other("temporary directory inside source tree"));
        }
        let digest = scan(&root, manifest, profile, Some(&dest))?;
        let snapshot = Self { dir, digest };
        snapshot.verify(manifest, profile)?;
        Ok(snapshot)
    }

    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    pub fn digest(&self) -> Hash {
        self.digest
    }

    pub fn verify(&self, manifest: &[u8], profile: &str) -> io::Result<()> {
        for name in RESERVED {
            match self.path().join(name).symlink_metadata() {
                Ok(_) => return Err(io::Error::other("reserved entry in snapshot")),
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e),
            }
        }
        if fingerprint(self.path(), manifest, profile)? != self.digest {
            return Err(io::Error::other("snapshot fingerprint changed"));
        }
        Ok(())
    }
}
