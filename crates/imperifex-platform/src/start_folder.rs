//! The folder the program starts in is the one its shells open in.

use std::path::{Path, PathBuf};

/// Where to go when `current` is the folder of the program or inside it, as when it
/// is opened from its shortcut: the folder of the user. A shell left there would
/// also keep that version from being removed.
fn better_than(current: &Path, program: &Path, home: Option<PathBuf>) -> Option<PathBuf> {
    home.filter(|_| current.starts_with(program))
}

/// Moves to the folder of the user if the program was started in its own.
pub fn leave_own_folder() {
    // Both through their links: the shortcut starts in the junction `current`.
    let real = |path: PathBuf| path.canonicalize().ok();
    let current = std::env::current_dir().ok().and_then(real);
    let program = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .and_then(real);
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from);
    let Some((current, program)) = current.zip(program) else {
        return;
    };
    if let Some(home) = better_than(&current, &program, home) {
        if let Err(error) = std::env::set_current_dir(&home) {
            imperifex_domain::log_warn!("the shells start in the folder of Imperifex: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_start_inside_the_program_goes_to_the_folder_of_the_user() {
        let program = Path::new("apps/imperifex/0.1.0");
        let home = || Some(PathBuf::from("home"));
        assert_eq!(better_than(program, program, home()), home());
        assert_eq!(better_than(&program.join("x"), program, home()), home());
        assert_eq!(better_than(Path::new("work"), program, home()), None);
        assert_eq!(better_than(program, program, None), None);
    }
}
