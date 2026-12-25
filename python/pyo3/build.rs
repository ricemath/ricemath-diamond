//! Copies the two Python sources that the module runs into `OUT_DIR`.
//!
//! The repository keeps them in `python/pyrmathdiamond/`; the source package keeps them in
//! `pyrmathdiamond/` at its root. This script takes the folder that exists.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

/// The Python sources, and the folders that may hold them, relative to this package.
const FILES: [&str; 2] = ["_errors.py", "_bounds.py"];
/// The folders that may hold the sources: in the repository, then in the source package.
const FOLDERS: [&str; 2] = ["../pyrmathdiamond", "../../pyrmathdiamond"];

fn main() -> io::Result<()> {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default());
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap_or_default());
    let folder = FOLDERS
        .iter()
        .map(|f| manifest.join(f))
        .find(|f| f.join(FILES[0]).is_file())
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "pyrmathdiamond folder not found"))?;
    let mut stdout = io::stdout();
    for name in FILES {
        let from: &Path = &folder.join(name);
        fs::copy(from, out.join(name))?;
        writeln!(stdout, "cargo:rerun-if-changed={}", from.display())?;
    }
    Ok(())
}
