//! Renaming a tab inside the window.

use imperifex_domain::input::{KeyInput, NamedKey};
use imperifex_domain::view::{Action, Pointer, RenamingView};

use super::tabs::two_tabs;
use super::*;
use crate::testing::FakeClipboard;

fn writes(text: &str) -> KeyInput {
    KeyInput {
        text: Some(text.into()),
        ..KeyInput::default()
    }
}

fn key(key: NamedKey) -> KeyInput {
    KeyInput {
        key: Some(key),
        ..KeyInput::default()
    }
}

fn names(core: &Core) -> Vec<String> {
    core.model().tabs
}

fn field(core: &Core) -> Option<RenamingView> {
    core.model().renaming
}

/// What a program does when it names its window.
fn the_program_names(core: &mut Core, tab: usize, title: &str) {
    core.output.tabs[tab].shell.terminal_mut().title = Some(title.into());
}

/// Two tabs, the second one seen, with the field open on it.
fn renaming() -> (Core, FakeLauncher) {
    let (mut core, launcher) = two_tabs();
    core.apply(Action::RenameTab(1));
    launcher.asked.borrow_mut().written.clear();
    (core, launcher)
}

#[test]
fn the_field_starts_with_the_name_selected_and_the_keys_stay_in_it() {
    let (mut core, launcher) = renaming();
    let open = field(&core).expect("open");
    assert_eq!((open.tab, open.selected), (1, true));
    assert_eq!(open.text, names(&core)[1]);
    for input in [writes("a"), writes("p"), writes("i"), key(NamedKey::Up)] {
        core.typed(&input);
    }
    assert_eq!(field(&core).expect("open").text, "api");
    // The tab keeps its name, and its width, until the field is accepted.
    assert_eq!(names(&core)[1], "Command Prompt");
    assert_eq!(core.typed(&key(NamedKey::Enter)), [WindowCommand::Redraw]);
    assert_eq!((field(&core), names(&core)[1].as_str()), (None, "api"));
    assert!(launcher.asked.borrow().written.is_empty());
}

#[test]
fn escape_leaves_the_name_and_a_name_given_wins_over_the_programs() {
    let (mut core, _) = renaming();
    core.typed(&writes("no"));
    core.typed(&key(NamedKey::Escape));
    assert_eq!(names(&core)[1], "Command Prompt");
    core.apply(Action::RenameTab(1));
    core.typed(&writes("mia"));
    core.typed(&key(NamedKey::Enter));
    the_program_names(&mut core, 1, "vim");
    // It is still hers after going away, coming back and changing size.
    core.apply(Action::SelectTab(0));
    core.apply(Action::SelectTab(1));
    core.fit(area(300, 100), area(300, 100), CELL, ms(10));
    assert_eq!(names(&core)[1], "mia");
    // Emptied, it follows the program again.
    core.apply(Action::RenameTab(1));
    core.typed(&key(NamedKey::Backspace));
    core.typed(&key(NamedKey::Enter));
    assert_eq!(names(&core)[1], "vim");
}

#[test]
fn accepting_without_a_change_does_not_fix_the_name() {
    let (mut core, _) = renaming();
    the_program_names(&mut core, 1, "otro");
    core.typed(&key(NamedKey::Enter));
    assert_eq!(names(&core)[1], "otro");
    the_program_names(&mut core, 1, "uno más");
    assert_eq!(names(&core)[1], "uno más");
}

#[test]
fn doing_anything_else_accepts_it_but_the_mouse_going_by_does_not() {
    let (mut core, _) = renaming();
    core.typed(&writes("api"));
    core.apply(Action::Output(Pointer::default()));
    // A third press on the same tab is not elsewhere.
    core.apply(Action::SelectTab(1));
    core.apply(Action::RenameTab(1));
    assert_eq!(field(&core).expect("open").text, "api");
    core.apply(Action::SelectTab(0));
    assert_eq!((field(&core), names(&core)[1].as_str()), (None, "api"));
    // A press on the output accepts too, and so does a key of the window.
    core.apply(Action::RenameTab(0));
    core.typed(&writes("web"));
    core.apply(Action::Output(Pointer {
        pressed: true,
        ..Pointer::default()
    }));
    assert_eq!(names(&core)[0], "web");
    core.apply(Action::RenameTab(0));
    core.typed(&writes("db"));
    core.next_tab(false);
    assert_eq!(names(&core)[0], "db");
    core.apply(Action::RenameTab(0));
    core.typed(&writes("log"));
    core.toggle_search();
    assert_eq!((field(&core), names(&core)[0].as_str()), (None, "log"));
}

#[test]
fn a_paste_is_written_in_the_field_and_a_closed_tab_takes_its_field_with_it() {
    let (mut core, launcher) = renaming();
    core.use_clipboard(Box::new(FakeClipboard::holding("uno\ndos")));
    core.paste();
    assert_eq!(field(&core).expect("open").text, "uno");
    assert!(launcher.asked.borrow().written.is_empty());
    core.remove_tab(1);
    assert_eq!(field(&core), None);
    assert_eq!(names(&core), ["PowerShell"]);
}
