//! What can be started here: whether a program is in a folder of the `PATH`,
//! and whether WSL has a Linux to run.

use std::path::Path;

use imperifex_domain::ports::Programs;

pub struct PathPrograms;

/// An alias of an app of the Store, as `pwsh.exe` may be, is a link that cannot
/// be followed: it is there all the same.
fn is_in(folders: impl Iterator<Item = std::path::PathBuf>, program: &str) -> bool {
    folders
        .filter(|folder| !folder.as_os_str().is_empty())
        .any(|folder| is_there(&folder.join(program)))
}

fn is_there(file: &Path) -> bool {
    std::fs::symlink_metadata(file).is_ok_and(|found| !found.is_dir())
}

impl Programs for PathPrograms {
    fn is_installed(&self, program: &str) -> bool {
        let path = std::env::var_os("PATH").unwrap_or_default();
        is_in(std::env::split_paths(&path), program)
    }

    #[cfg(windows)]
    fn has_linux(&self) -> bool {
        crate::wsl::has_distribution().unwrap_or_else(|error| {
            imperifex_domain::log_warn!("whether WSL has a Linux is not known: {error}");
            false
        })
    }

    /// WSL is only of Windows.
    #[cfg(not(windows))]
    fn has_linux(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_of_a_folder_of_the_path_is_found_and_a_folder_is_not() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        let folders = || [here.to_path_buf()].into_iter();
        assert!(is_in(folders(), "Cargo.toml"));
        assert!(!is_in(folders(), "src"));
        assert!(!is_in(folders(), "nothing.exe"));
    }
}
