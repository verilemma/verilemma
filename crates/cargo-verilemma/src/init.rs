use std::{
    fs::File,
    io::{ErrorKind, Write},
    path::Path,
};

const TEMPLATE: &str = include_str!("../templates/verilemma.toml");

pub fn create(path: &Path) -> Result<(), String> {
    let mut file = File::create_new(path).map_err(|error| {
        if error.kind() == ErrorKind::AlreadyExists {
            format!(
                "{} already exists, refusing to overwrite it",
                path.display()
            )
        } else {
            format!("cannot create {}: {error}", path.display())
        }
    })?;
    file.write_all(TEMPLATE.as_bytes())
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    println!(
        "Created {}. Replace the example declaration before planning.",
        path.display()
    );
    Ok(())
}
