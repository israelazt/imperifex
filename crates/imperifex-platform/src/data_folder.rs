//! Where Imperifex keeps what it writes: `%LOCALAPPDATA%\Fexarium\Imperifex`, the
//! `data_dirs` of `fexarium.json`. Until 0.1.0 it was `%APPDATA%\Imperifex`: what is
//! there is copied once, and left as it is.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const NAME: &str = "Imperifex";

fn variable(name: &str) -> Result<OsString, String> {
    std::env::var_os(name).ok_or_else(|| format!("no hay %{name}%"))
}

/// It may not exist yet.
pub fn data_folder() -> Result<PathBuf, String> {
    let local = variable("LOCALAPPDATA")?;
    Ok(Path::new(&local).join("Fexarium").join(NAME))
}

/// Copies the data of before to where it lives now. Says whether it copied.
pub fn adopt_old_data() -> Result<bool, String> {
    let old = Path::new(&variable("APPDATA")?).join(NAME);
    adopt(&old, &data_folder()?)
}

/// Only when `new` is not there yet. The copy is made aside and renamed at the end,
/// so a half made one never counts.
fn adopt(old: &Path, new: &Path) -> Result<bool, String> {
    if new.exists() || !old.is_dir() {
        return Ok(false);
    }
    let mut name = new.as_os_str().to_owned();
    name.push(".copying");
    let aside = PathBuf::from(name);
    let failed = |e: io::Error| {
        format!(
            "no se pudo copiar {} a {}: {e}",
            old.display(),
            new.display()
        )
    };
    if aside.exists() {
        fs::remove_dir_all(&aside).map_err(failed)?;
    }
    copy_folder(old, &aside).map_err(failed)?;
    match fs::rename(&aside, new) {
        Ok(()) => Ok(true),
        // Another window of Imperifex got there first.
        Err(_) if new.is_dir() => Ok(false),
        Err(error) => Err(failed(error)),
    }
}

/// Files and folders; a link is not followed nor copied.
fn copy_folder(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let target = to.join(entry.file_name());
        if kind.is_dir() {
            copy_folder(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
