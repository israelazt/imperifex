//! The search box and the links inside the window.

use std::cell::RefCell;
use std::rc::Rc;

use imperifex_domain::input::{KeyInput, NamedKey};
use imperifex_domain::ports::LinkOpener;
use imperifex_domain::view::{Action, Keys, Pointer};

use super::*;
use crate::testing::FakeClipboard;

/// What was asked to be opened. Its clones share it.
#[derive(Clone, Default)]
struct Opened(Rc<RefCell<Vec<String>>>);

impl LinkOpener for Opened {
    fn open(&self, address: &str) -> Result<(), String> {
        self.0.borrow_mut().push(address.into());
        Ok(())
    }
}

const CTRL: Keys = Keys {
    shift: false,
    ctrl: true,
    alt: false,
};

/// A window of 40 by 10 whose shell wrote thirty lines: "linea 0" to "linea
/// 29", with an address on the last row.
fn window() -> (Core, FakeLauncher) {
    let mut text: String = (0..30).map(|n| format!("linea {n}\r\n")).collect();
    text.push_str("ver https://a.example/x.");
    let (mut core, launcher) = running(says(&text));
    read(&mut core);
    draw(&mut core);
    (core, launcher)
}

fn typed(core: &mut Core, text: &str) -> Vec<WindowCommand> {
    core.typed(&KeyInput {
        text: Some(text.into()),
        ..KeyInput::default()
    })
}

fn key(core: &mut Core, key: NamedKey, shift: bool) -> Vec<WindowCommand> {
    core.typed(&KeyInput {
        key: Some(key),
        shift,
        ..KeyInput::default()
    })
}

fn found(core: &Core) -> (String, Option<(usize, usize)>) {
    let view = core.model().search.expect("open");
    (view.query, view.found)
}

/// The row of the view where the match shown is, and the top of the view.
fn shown_row(core: &Core) -> (i64, isize) {
    let damage = Default::default();
    let picture = core.picture(&damage).expect("a picture");
    let stretch = picture.selected.expect("a match");
    (stretch.from.0 - picture.first as i64, picture.first)
}

#[test]
fn what_is_typed_in_the_box_is_looked_for_and_never_reaches_the_shell() {
    let (mut core, launcher) = window();
    assert_eq!(core.toggle_search(), [WindowCommand::Redraw]);
    for letter in ["L", "i", "n", "e", "a", " ", "2"] {
        typed(&mut core, letter);
    }
    // "linea 2" and 20 to 29, the newest shown.
    assert_eq!(found(&core), ("Linea 2".into(), Some((11, 11))));
    key(&mut core, NamedKey::Backspace, false);
    key(&mut core, NamedKey::Backspace, false);
    assert_eq!(found(&core).1, Some((30, 30)));
    assert!(launcher.asked.borrow().written.is_empty());
}

#[test]
fn enter_goes_to_older_matches_bringing_them_into_view_and_around() {
    let (mut core, _) = window();
    core.toggle_search();
    typed(&mut core, "linea 1");
    // "linea 1" and 10 to 19.
    assert_eq!(found(&core).1, Some((11, 11)));
    for _ in 0..10 {
        key(&mut core, NamedKey::Enter, false);
        let (row, _) = shown_row(&core);
        assert!((0..10).contains(&row), "{row}");
    }
    assert_eq!(found(&core).1, Some((1, 11)));
    assert!(shown_row(&core).1 < -15, "far back in the history");
    key(&mut core, NamedKey::Enter, false);
    assert_eq!(found(&core).1, Some((11, 11)));
    key(&mut core, NamedKey::Enter, true);
    assert_eq!(found(&core).1, Some((1, 11)));
}

#[test]
fn escape_closes_it_and_the_keys_go_to_the_shell_again() {
    let (mut core, launcher) = window();
    core.toggle_search();
    typed(&mut core, "nothing like it");
    assert_eq!(found(&core).1, None);
    assert_eq!(
        key(&mut core, NamedKey::Escape, false),
        [WindowCommand::Redraw]
    );
    assert_eq!(core.model().search, None);
    typed(&mut core, "x");
    assert_eq!(launcher.asked.borrow().written, b"x");
}

#[test]
fn a_paste_goes_into_the_box_and_its_buttons_go_through_the_matches() {
    let (mut core, launcher) = window();
    core.use_clipboard(Box::new(FakeClipboard::holding("linea 3\nrm x")));
    core.toggle_search();
    core.paste();
    assert_eq!(found(&core), ("linea 3".into(), Some((1, 1))));
    assert!(launcher.asked.borrow().written.is_empty());
    assert_eq!(core.apply(Action::SearchOlder), [WindowCommand::Redraw]);
    assert_eq!(core.apply(Action::SearchBox), []);
    assert_eq!(core.apply(Action::CloseSearch), [WindowCommand::Redraw]);
    assert_eq!(core.model().search, None);
}

/// The place of the cell at `column` of the last of the ten rows.
fn on_last_row(column: i32) -> (i32, i32) {
    (16 + column * 10 + 2, 56 + 9 * 20 + 5)
}

fn at(core: &mut Core, place: (i32, i32), keys: Keys, pressed: bool) -> Vec<WindowCommand> {
    core.apply(Action::Output(Pointer {
        position: Some(place),
        held_from: pressed.then_some(place),
        pressed,
        keys,
        ..Pointer::default()
    }))
}

#[test]
fn with_ctrl_a_link_under_the_mouse_is_shown_and_a_click_opens_it() {
    let (mut core, _) = window();
    let opened = Opened::default();
    core.use_links(Box::new(opened.clone()));
    let on_it = on_last_row(8);
    at(&mut core, on_it, Keys::default(), false);
    assert!(!core.model().on_link, "not without Ctrl");
    assert_eq!(at(&mut core, on_it, CTRL, false), [WindowCommand::Redraw]);
    assert!(core.model().on_link);
    let damage = Default::default();
    let link = core.picture(&damage).and_then(|picture| picture.link);
    assert_eq!(link.map(|link| (link.from.1, link.to.1)), Some((4, 23)));
    at(&mut core, on_it, CTRL, true);
    assert_eq!(opened.0.borrow().as_slice(), ["https://a.example/x"]);
    assert!(core
        .picture(&damage)
        .is_some_and(|picture| picture.selected.is_none()));
    at(&mut core, on_last_row(1), CTRL, false);
    assert!(!core.model().on_link, "off the address");
}

#[test]
fn without_ctrl_or_off_a_link_a_click_selects_and_opens_nothing() {
    let (mut core, _) = window();
    let opened = Opened::default();
    core.use_links(Box::new(opened.clone()));
    at(&mut core, on_last_row(8), Keys::default(), true);
    at(&mut core, on_last_row(1), CTRL, true);
    assert!(opened.0.borrow().is_empty());
}

#[test]
fn a_program_that_asked_for_the_mouse_gets_a_ctrl_click_on_a_link() {
    let (mut core, launcher) = window();
    let opened = Opened::default();
    core.use_links(Box::new(opened.clone()));
    core.ask_for_the_mouse(MouseTracking::Clicks);
    at(&mut core, on_last_row(8), CTRL, true);
    assert!(opened.0.borrow().is_empty());
    assert!(!launcher.asked.borrow().written.is_empty());
}
