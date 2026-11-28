//! The mouse on the output inside the window.

use imperifex_domain::input::{KeyInput, NamedKey};
use imperifex_domain::view::{Action, Button, Keys, Pointer};

use super::*;
use crate::testing::FakeClipboard;

const SHIFT: Keys = Keys {
    shift: true,
    ctrl: false,
    alt: false,
};

/// A window whose shell wrote `text`, in an area at (16, 56) with 40 by 10
/// cells of 10 by 20.
fn showing(text: &str) -> (Core, FakeLauncher, FakeClipboard) {
    let (mut core, launcher) = running(says(text));
    let clipboard = FakeClipboard::default();
    core.use_clipboard(Box::new(clipboard.clone()));
    read(&mut core);
    draw(&mut core);
    (core, launcher, clipboard)
}

/// A place in the cell at `column` and `row`, on its left or right half.
fn at(column: i32, row: i32, right: bool) -> (i32, i32) {
    (
        16 + column * 10 + if right { 7 } else { 2 },
        56 + row * 20 + 5,
    )
}

fn pointer(place: (i32, i32)) -> Pointer {
    Pointer {
        position: Some(place),
        ..Pointer::default()
    }
}

fn press(core: &mut Core, place: (i32, i32), keys: Keys) -> Vec<WindowCommand> {
    core.apply(Action::Output(Pointer {
        held_from: Some(place),
        pressed: true,
        keys,
        ..pointer(place)
    }))
}

fn move_held(core: &mut Core, place: (i32, i32)) -> Vec<WindowCommand> {
    core.apply(Action::Output(Pointer {
        held_from: Some(place),
        ..pointer(place)
    }))
}

fn release(core: &mut Core, place: (i32, i32)) -> Vec<WindowCommand> {
    core.apply(Action::Output(Pointer {
        released: true,
        ..pointer(place)
    }))
}

fn drag(core: &mut Core, from: (i32, i32), to: (i32, i32)) {
    press(core, from, Keys::default());
    move_held(core, to);
    release(core, to);
}

fn right_click(core: &mut Core, place: (i32, i32)) -> Vec<WindowCommand> {
    core.apply(Action::Output(Pointer {
        other: Some((Button::Right, true)),
        ..pointer(place)
    }))
}

fn selected(core: &Core) -> bool {
    let damage = Default::default();
    core.picture(&damage).expect("a picture").selected.is_some()
}

fn ctrl_c() -> KeyInput {
    KeyInput {
        text: Some("\u{3}".into()),
        ctrl: true,
        ..KeyInput::default()
    }
}

fn copied(clipboard: &FakeClipboard) -> Option<String> {
    clipboard.text.borrow().clone()
}

fn written(launcher: &FakeLauncher) -> String {
    String::from_utf8_lossy(&launcher.asked.borrow().written).into_owned()
}

#[test]
fn what_is_dragged_over_is_selected_and_ctrl_c_copies_it_instead_of_interrupting() {
    let (mut core, launcher, clipboard) = showing("hola mundo\r\nadios");
    drag(&mut core, at(5, 0, false), at(4, 1, true));
    assert!(selected(&core));
    assert_eq!(core.typed(&ctrl_c()), [WindowCommand::Redraw]);
    assert_eq!(copied(&clipboard).as_deref(), Some("mundo\r\nadios"));
    assert!(!selected(&core));
    assert_eq!(written(&launcher), "");
    core.typed(&ctrl_c());
    assert_eq!(written(&launcher), "\u{3}", "with nothing selected");
}

#[test]
fn escape_only_lets_go_and_any_other_key_lets_go_and_is_typed() {
    let (mut core, launcher, _) = showing("hola");
    drag(&mut core, at(0, 0, false), at(3, 0, true));
    let escape = KeyInput {
        key: Some(NamedKey::Escape),
        ..KeyInput::default()
    };
    assert_eq!(core.typed(&escape), [WindowCommand::Redraw]);
    assert!(!selected(&core));
    assert_eq!(written(&launcher), "");
    drag(&mut core, at(0, 0, false), at(3, 0, true));
    // Shift alone writes nothing.
    core.typed(&KeyInput {
        shift: true,
        ..KeyInput::default()
    });
    assert!(selected(&core));
    let typed = KeyInput {
        text: Some("x".into()),
        ..KeyInput::default()
    };
    assert_eq!(core.typed(&typed), [WindowCommand::Redraw]);
    assert!(!selected(&core));
    assert_eq!(written(&launcher), "x");
}

#[test]
fn a_click_selects_nothing_and_shift_with_another_takes_up_to_there() {
    let (mut core, _, clipboard) = showing("hola mundo");
    drag(&mut core, at(0, 0, false), at(0, 0, false));
    assert!(!selected(&core));
    drag(&mut core, at(0, 0, false), at(1, 0, true));
    press(&mut core, at(3, 0, true), SHIFT);
    release(&mut core, at(3, 0, true));
    core.copy_selection();
    assert_eq!(copied(&clipboard).as_deref(), Some("hola"));
}

#[test]
fn the_right_button_copies_what_is_selected_and_with_nothing_pastes() {
    let (mut core, launcher, clipboard) = showing("hola");
    drag(&mut core, at(0, 0, false), at(3, 0, true));
    right_click(&mut core, at(20, 5, false));
    assert_eq!(copied(&clipboard).as_deref(), Some("hola"));
    assert_eq!(written(&launcher), "");
    right_click(&mut core, at(20, 5, false));
    assert_eq!(written(&launcher), "hola");
}

#[test]
fn a_press_outside_the_output_does_nothing() {
    let (mut core, _, _) = showing("hola");
    for place in [(5, 60), (30, 10), (30, 56 + 200)] {
        assert_eq!(press(&mut core, place, Keys::default()), [], "{place:?}");
        assert_eq!(right_click(&mut core, place), [], "{place:?}");
    }
}

#[test]
fn a_program_that_asked_for_the_mouse_gets_clicks_and_drags_and_shift_takes_them_back() {
    let (mut core, launcher, _) = showing("hola");
    core.ask_for_the_mouse(MouseTracking::Drags);
    press(&mut core, at(1, 0, false), Keys::default());
    // Twice in the same cell is told once.
    move_held(&mut core, at(3, 1, false));
    move_held(&mut core, at(3, 1, true));
    release(&mut core, at(3, 1, true));
    right_click(&mut core, at(0, 0, false));
    core.apply(Action::Output(Pointer {
        other: Some((Button::Right, false)),
        ..pointer(at(0, 0, false))
    }));
    let expected = "\x1b[<0;2;1M\x1b[<32;4;2M\x1b[<0;4;2m\x1b[<2;1;1M\x1b[<2;1;1m";
    assert_eq!(written(&launcher), expected);
    assert!(!selected(&core));
    launcher.asked.borrow_mut().written.clear();
    press(&mut core, at(0, 0, false), SHIFT);
    move_held(&mut core, at(3, 0, true));
    release(&mut core, at(3, 0, true));
    assert!(selected(&core));
    assert_eq!(written(&launcher), "");
}

#[test]
fn moves_without_a_button_are_told_only_to_a_program_that_asked_for_every_one() {
    let (mut core, launcher, _) = showing("hola");
    core.ask_for_the_mouse(MouseTracking::Drags);
    core.apply(Action::Output(pointer(at(2, 2, false))));
    assert_eq!(written(&launcher), "");
    core.ask_for_the_mouse(MouseTracking::Moves);
    core.apply(Action::Output(pointer(at(2, 2, false))));
    assert_eq!(written(&launcher), "\x1b[<35;3;3M");
}

#[test]
fn what_a_program_writes_over_is_not_selected_any_more() {
    let (mut core, _) = running(Script {
        output: vec![
            data("hola"),
            imperifex_domain::ports::PtyRead::Nothing,
            data("\r\nmas"),
            imperifex_domain::ports::PtyRead::Nothing,
            data("\u{8}"),
        ],
        ..Script::default()
    });
    read(&mut core);
    draw(&mut core);
    drag(&mut core, at(0, 0, false), at(3, 0, true));
    read(&mut core);
    draw(&mut core);
    assert!(selected(&core), "what is under it can change");
}

#[test]
fn dragging_past_the_top_looks_back_a_row_at_a_time_and_takes_it_along() {
    let lines: String = (0..30).map(|n| format!("linea {n}\r\n")).collect();
    let (mut core, _, clipboard) = showing(&lines);
    press(&mut core, at(39, 8, true), Keys::default());
    assert_eq!(core.autoscrolls_in(), None);
    move_held(&mut core, (17, 20));
    assert!(core.autoscrolls_in().is_some());
    assert_eq!(core.autoscroll(), [WindowCommand::Redraw]);
    assert_eq!(core.autoscroll(), [WindowCommand::Redraw]);
    release(&mut core, (17, 20));
    assert_eq!(core.autoscrolls_in(), None);
    core.copy_selection();
    let found = copied(&clipboard).expect("a copy");
    // The last 9 rows show lines 21 to 29; two more back is 19.
    assert!(found.starts_with("linea 19\r\n"), "{found}");
    assert!(found.ends_with("linea 29"), "{found}");
}
