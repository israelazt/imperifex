//! Which programs hang from a shell: what closing its console would end.

/// A process as the system lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub id: u32,
    pub parent: u32,
    /// The name of its program's file.
    pub name: String,
}

/// What the console brings with it, which is nobody's work.
const OF_THE_CONSOLE: [&str; 2] = ["conhost.exe", "openconsole.exe"];

/// The names of the programs started by the process `root`, and by those, in
/// `listed`; each name once and without its `.exe`.
pub fn started_by(root: u32, listed: &[Listed]) -> Vec<String> {
    // The list says who started each one by a number that the system gives
    // again once its process left: a number is followed only once.
    let mut seen = vec![root];
    let mut names: Vec<String> = Vec::new();
    let mut next = 0;
    while let Some(&parent) = seen.get(next) {
        next += 1;
        for process in listed.iter().filter(|process| process.parent == parent) {
            if seen.contains(&process.id) {
                continue;
            }
            seen.push(process.id);
            let lower = process.name.to_ascii_lowercase();
            if OF_THE_CONSOLE.contains(&lower.as_str()) {
                continue;
            }
            let name = match lower.strip_suffix(".exe") {
                Some(stem) => &process.name[..stem.len()],
                None => &process.name,
            };
            if !names.iter().any(|found| found == name) {
                names.push(name.to_string());
            }
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(all: &[(u32, u32, &str)]) -> Vec<Listed> {
        all.iter()
            .map(|&(id, parent, name)| Listed {
                id,
                parent,
                name: name.into(),
            })
            .collect()
    }

    #[test]
    fn all_that_hangs_from_the_shell_counts_once_and_nothing_else_does() {
        let found = listed(&[
            (10, 1, "powershell.exe"),
            (11, 10, "conhost.exe"),
            (12, 10, "node.EXE"),
            (13, 12, "cargo"),
            (14, 12, "node.EXE"),
            (20, 1, "other.exe"),
        ]);
        assert_eq!(started_by(10, &found), ["node", "cargo"]);
        assert!(started_by(13, &found).is_empty());
    }

    #[test]
    fn numbers_given_again_that_make_a_circle_end() {
        let found = listed(&[(2, 1, "a.exe"), (1, 2, "b.exe"), (3, 3, "c.exe")]);
        assert_eq!(started_by(1, &found), ["a"]);
    }
}
