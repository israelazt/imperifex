//! In a folder of their own under the temporary one: never in the real ones.

use std::fs;
use std::path::PathBuf;

use super::*;

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let id = std::process::id();
        let folder = std::env::temp_dir().join(format!("imperifex-data-{id}-{name}"));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        Self(folder)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_old_data_is_copied_once_and_left_where_it_was() {
    let scratch = Scratch::new("once");
    let (old, new) = (scratch.0.join("old"), scratch.0.join("fam").join("new"));
    fs::create_dir_all(old.join("history")).unwrap();
    fs::write(old.join("settings.json"), "a").unwrap();
    fs::write(old.join("history").join("cmd.txt"), "dir").unwrap();
    fs::create_dir_all(scratch.0.join("fam")).unwrap();

    assert_eq!(adopt(&old, &new), Ok(true));
    assert_eq!(fs::read_to_string(new.join("settings.json")).unwrap(), "a");
    let history = new.join("history").join("cmd.txt");
    assert_eq!(fs::read_to_string(history).unwrap(), "dir");
    assert!(old.join("settings.json").is_file());

    fs::write(old.join("settings.json"), "b").unwrap();
    assert_eq!(adopt(&old, &new), Ok(false));
    assert_eq!(fs::read_to_string(new.join("settings.json")).unwrap(), "a");
}

#[test]
fn a_copy_that_was_left_half_made_is_made_again() {
    let scratch = Scratch::new("half");
    let (old, new) = (scratch.0.join("old"), scratch.0.join("new"));
    fs::create_dir_all(&old).unwrap();
    fs::write(old.join("settings.json"), "a").unwrap();
    fs::create_dir_all(scratch.0.join("new.copying")).unwrap();
    fs::write(scratch.0.join("new.copying").join("junk"), "x").unwrap();

    assert_eq!(adopt(&old, &new), Ok(true));
    assert!(!new.join("junk").exists());
    assert!(!scratch.0.join("new.copying").exists());
}

#[test]
fn without_old_data_nothing_is_made() {
    let scratch = Scratch::new("none");
    let new = scratch.0.join("new");
    assert_eq!(adopt(&scratch.0.join("old"), &new), Ok(false));
    assert!(!new.exists());
}
