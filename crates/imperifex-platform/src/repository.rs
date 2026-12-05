//! The branch of a folder, read from its repository's files. No program is run.

use std::fs;
use std::io::Read;
use std::path::Path;

use imperifex_domain::ports::Repository;
use imperifex_domain::repository::{git_folder, head_name, is_on_the_network};

/// `HEAD` and a `.git` file are a line: more than this is not one of them.
const LONGEST: u64 = 4096;

pub struct GitFiles;

impl Repository for GitFiles {
    fn head(&self, folder: &str) -> Option<String> {
        if is_on_the_network(folder) {
            return None;
        }
        let folder = Path::new(folder);
        if !folder.is_absolute() {
            return None;
        }
        let (at, git) = folder
            .ancestors()
            .map(|at| (at, at.join(".git")))
            .find(|(_, git)| git.exists())?;
        let git = if git.is_file() {
            let target = line_of(&git)?;
            let target = git_folder(&target)?;
            if is_on_the_network(target) {
                return None;
            }
            at.join(target)
        } else {
            git
        };
        head_name(&line_of(&git.join("HEAD"))?)
    }
}

fn line_of(path: &Path) -> Option<String> {
    let mut text = String::new();
    let file = fs::File::open(path).ok()?;
    file.take(LONGEST).read_to_string(&mut text).ok()?;
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().expect("a folder")).expect("made");
        fs::write(path, text).expect("written");
    }

    #[test]
    fn the_branch_is_found_from_inside_and_through_a_worktree() {
        let root = std::env::temp_dir().join(format!("imperifex-git-{}", std::process::id()));
        written(&root.join("a/.git/HEAD"), "ref: refs/heads/main\n");
        written(&root.join("a/src/x"), "");
        written(
            &root.join("a/.git/worktrees/w/HEAD"),
            "ref: refs/heads/other\n",
        );
        written(&root.join("w/.git"), "gitdir: ../a/.git/worktrees/w\n");
        written(&root.join("loose/.git"), "nothing\n");
        let head = |folder: &str| GitFiles.head(&root.join(folder).to_string_lossy());
        assert_eq!(head("a/src").as_deref(), Some("main"));
        assert_eq!(head("w").as_deref(), Some("other"));
        assert_eq!(head("loose"), None);
        assert_eq!(GitFiles.head("relative"), None);
        fs::remove_dir_all(&root).expect("removed");
    }
}
