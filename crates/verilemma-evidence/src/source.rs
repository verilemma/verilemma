use super::Hash;
use sha2::{Digest, Sha256};
use std::{fs, io, path::Path};

// Length prefixes distinguish adjacent fields even when names contain separators.
fn field(hash: &mut Sha256, bytes: &[u8]) {
    hash.update((bytes.len() as u64).to_be_bytes());
    hash.update(bytes);
}

fn visit(root: &Path, dir: &Path, hash: &mut Sha256) -> io::Result<()> {
    let mut entries = fs::read_dir(dir)?.collect::<io::Result<Vec<_>>>()?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let relative = path.strip_prefix(root).expect("directory entry below root");
        if matches!(
            relative.to_str(),
            Some(".git" | "target" | ".local-history")
        ) {
            continue;
        }
        let name = relative
            .to_str()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "non-UTF-8 input path"))?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            field(hash, b"dir");
            field(hash, name.as_bytes());
            visit(root, &path, hash)?;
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
    let root = root.canonicalize()?;
    let mut hash = Sha256::new();
    field(&mut hash, b"verilemma-source-v1");
    field(&mut hash, manifest);
    field(&mut hash, profile.as_bytes());
    visit(&root, &root, &mut hash)?;
    Ok(Hash(hash.finalize().into()))
}
