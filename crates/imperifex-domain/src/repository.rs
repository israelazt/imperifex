//! What is read of a git repository without running git: the branch, from its
//! `HEAD`; and how a folder is shown.

/// The name of what `HEAD` says: the branch, or the first 7 characters of the
/// commit when none is checked out.
pub fn head_name(head: &str) -> Option<String> {
    let head = head.lines().next()?.trim();
    if let Some(target) = head.strip_prefix("ref: ") {
        let name = target.strip_prefix("refs/heads/").unwrap_or(target);
        let seen = !name.is_empty() && !name.chars().any(char::is_control);
        return seen.then(|| name.to_string());
    }
    let commit = head.len() >= 40 && head.bytes().all(|byte| byte.is_ascii_hexdigit());
    commit.then(|| head[..7].to_string())
}

/// Where the repository is, from the `.git` that is a file: that of a worktree
/// or of a submodule.
pub fn git_folder(file: &str) -> Option<&str> {
    let target = file.lines().next()?.strip_prefix("gitdir: ")?.trim();
    (!target.is_empty()).then_some(target)
}

/// Whether a folder is on another computer: those are not read, which could
/// take long or reach out to it.
pub fn is_on_the_network(folder: &str) -> bool {
    folder.starts_with("\\\\") || folder.starts_with("//")
}

/// `folder` with the user's `home` written as `~` (P16).
pub fn shown_folder(folder: &str, home: Option<&str>) -> String {
    let home = home.map(|home| home.trim_end_matches('\\')).unwrap_or("");
    let start = folder.get(..home.len());
    let rest = folder.get(home.len()..).unwrap_or("");
    let inside = !home.is_empty()
        && start.is_some_and(|start| start.eq_ignore_ascii_case(home))
        && (rest.is_empty() || rest.starts_with('\\'));
    if inside {
        format!("~{rest}")
    } else {
        folder.to_string()
    }
}

/// How many files `git status --porcelain=v1` names: a line each.
pub fn changed_files(porcelain: &str) -> u32 {
    let lines = porcelain.lines().filter(|line| !line.is_empty());
    u32::try_from(lines.count()).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn head_names_a_branch_or_a_commit() {
        let branch = head_name("ref: refs/heads/feat/x\n");
        assert_eq!(branch.as_deref(), Some("feat/x"));
        let commit = head_name("4dadd424dadd424dadd424dadd424dadd424dadd\n");
        assert_eq!(commit.as_deref(), Some("4dadd42"));
        for nothing in ["", "ref: ", "no", "4dadd42"] {
            assert_eq!(head_name(nothing), None, "{nothing:?}");
        }
    }

    #[test]
    fn a_git_file_points_to_the_repository() {
        assert_eq!(git_folder("gitdir: ../x/.git\n"), Some("../x/.git"));
        assert_eq!(git_folder("something else"), None);
    }

    #[test]
    fn network_folders_are_told_apart() {
        assert!(is_on_the_network("\\\\server\\share"));
        assert!(!is_on_the_network("C:\\a"));
    }

    #[test]
    fn the_users_folder_is_written_short() {
        let home = Some("C:\\Users\\Ana");
        let shown = |folder| shown_folder(folder, home);
        assert_eq!(shown("c:\\users\\ana\\code"), "~\\code");
        assert_eq!(shown("C:\\Users\\Ana"), "~");
        assert_eq!(shown("C:\\Users\\Anabel"), "C:\\Users\\Anabel");
        assert_eq!(shown("D:\\ñ"), "D:\\ñ");
        assert_eq!(shown_folder("D:\\x", None), "D:\\x");
    }

    #[test]
    fn each_line_of_the_status_is_a_changed_file() {
        assert_eq!(changed_files(""), 0);
        assert_eq!(changed_files(" M a.rs\nA  b.rs\n"), 2);
    }
}
