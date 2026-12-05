//! The shell inside the window.

use std::time::Duration;

use imperifex_domain::draw::Rect;
use imperifex_domain::font::CellSize;
use imperifex_domain::input::KeyInput;
use imperifex_domain::terminal::MouseTracking;

use super::*;
use crate::testing::{data, fake_parser, no_wake, FakeClock, FakeLauncher, Script};

const CELL: CellSize = CellSize {
    width: 10,
    height: 20,
    baseline: 15,
    natural: 20,
};

fn area(width: u32, height: u32) -> Rect {
    Rect {
        x: 16,
        y: 56,
        width,
        height,
    }
}

fn ms(time: u64) -> Duration {
    Duration::from_millis(time)
}

fn open(core: &mut Core, launcher: &FakeLauncher) -> bool {
    core.open_shell(&Start {
        launcher,
        new_parser: &fake_parser,
        wake: no_wake(),
    })
}

/// A window of 800 by 600 with room for 40 by 10, and its shell.
fn running(script: Script) -> (Core, FakeLauncher) {
    let launcher = FakeLauncher::running(script);
    let mut core = core_with(ThemeChoice::Dark, &FakeAppearance::dark(true));
    core.resized((800, 600), false);
    core.fit(area(400, 200), area(400, 200), CELL, ms(0));
    assert!(open(&mut core, &launcher));
    (core, launcher)
}

impl Core {
    /// As if the program had asked to be told of the mouse, in digits.
    fn ask_for_the_mouse(&mut self, tracking: MouseTracking) {
        let tab = self.output.tab_mut().expect("a shell");
        tab.terminal_mut().modes.mouse = tracking;
        tab.terminal_mut().modes.mouse_digits = true;
    }
}

fn says(text: &str) -> Script {
    Script {
        output: vec![data(text)],
        ..Script::default()
    }
}

fn read(core: &mut Core) -> Vec<WindowCommand> {
    core.read_output(&FakeClock::ticking(1))
}

fn draw(core: &mut Core) {
    core.take_damage();
    core.was_shown(DrawList::default());
}

#[test]
fn the_shell_opens_once_with_the_columns_and_rows_that_fit() {
    let mut core = core_with(ThemeChoice::Dark, &FakeAppearance::dark(true));
    let launcher = FakeLauncher::default();
    assert!(!open(&mut core, &launcher), "no room is known yet");
    core.fit(area(409, 219), area(409, 219), CELL, ms(0));
    assert!(open(&mut core, &launcher));
    assert!(!open(&mut core, &launcher));
    let started = launcher.asked.borrow().started.clone();
    assert_eq!(started, [("pwsh.exe".into(), 40, 10)]);
}

#[test]
fn with_no_shell_the_window_says_it_in_its_language_and_why() {
    let launcher = FakeLauncher {
        missing: vec!["pwsh.exe", "powershell.exe"],
        ..FakeLauncher::default()
    };
    let mut core = core_with(ThemeChoice::Dark, &FakeAppearance::dark(true));
    core.fit(area(400, 200), area(400, 200), CELL, ms(0));
    assert!(open(&mut core, &launcher));
    assert_eq!(
        core.model().notice,
        [
            "The shell could not be opened.",
            "powershell.exe is not installed"
        ]
    );
    assert!(core.picture(&Default::default()).is_none());
}

#[test]
fn output_asks_for_one_frame_and_waits_for_it_before_reading_more() {
    let (mut core, _) = running(Script {
        output: vec![
            data("a"),
            imperifex_domain::ports::PtyRead::Nothing,
            data("b"),
        ],
        ..Script::default()
    });
    assert_eq!(read(&mut core), [WindowCommand::Redraw]);
    assert!(!core.has_unread());
    // More arrives before the frame is drawn: it stays where it is.
    assert_eq!(read(&mut core), []);
    assert!(!core.has_unread(), "not before the frame");
    draw(&mut core);
    assert!(core.has_unread());
    assert_eq!(read(&mut core), [WindowCommand::Redraw]);
}

#[test]
fn a_window_that_is_not_seen_goes_on_reading() {
    let (mut core, _) = running(Script {
        output: vec![
            data("a"),
            imperifex_domain::ports::PtyRead::Nothing,
            data("b"),
        ],
        ..Script::default()
    });
    read(&mut core);
    core.resized((0, 0), false);
    assert_eq!(read(&mut core), [WindowCommand::Redraw]);
}

#[test]
fn a_frame_that_failed_does_not_hold_the_output_back() {
    let (mut core, _) = running(says("a"));
    read(&mut core);
    read(&mut core);
    core.not_shown();
    assert!(core.has_unread());
}

#[test]
fn a_shell_that_ends_closes_the_window() {
    let (mut core, launcher) = running(Script {
        leaves: Some(0),
        ..Script::default()
    });
    read(&mut core);
    assert_eq!(launcher.asked.borrow().closed, 1);
    // The first frame of the new screen.
    draw(&mut core);
    assert_eq!(read(&mut core), [WindowCommand::Close]);
    assert!(!core.has_unread());
}

#[test]
fn the_shell_takes_the_windows_new_size_once_it_settles() {
    let (mut core, launcher) = running(Script::default());
    core.fit(area(400, 200), area(400, 200), CELL, ms(0));
    assert_eq!(core.settles_in(ms(0)), None);
    core.fit(area(500, 300), area(500, 300), CELL, ms(10));
    assert_eq!(core.settles_in(ms(60)), Some(ms(50)));
    assert_eq!(core.settle_size(ms(60)), []);
    assert_eq!(core.settle_size(ms(110)), [WindowCommand::Redraw]);
    assert_eq!(launcher.asked.borrow().resized, [(50, 15)]);
}

#[test]
fn the_tab_is_named_after_the_shell_that_opened_and_there_is_none_without_it() {
    let (core, _) = running(Script::default());
    assert_eq!(core.model().profile.as_deref(), Some("PowerShell"));
    let none = core_with(ThemeChoice::Dark, &FakeAppearance::dark(true));
    assert_eq!(none.model().profile, None);
}

#[test]
fn what_is_typed_reaches_the_shell() {
    let (mut core, launcher) = running(Script::default());
    core.typed(&KeyInput {
        text: Some("ls".into()),
        ..KeyInput::default()
    });
    assert_eq!(launcher.asked.borrow().written, b"ls");
}

#[test]
fn the_picture_is_the_terminal_where_it_was_fitted_with_the_windows_looks() {
    let (mut core, _) = running(says("hi"));
    core.set_scale(1.5);
    core.set_focused(false);
    read(&mut core);
    let damage = core.take_damage();
    assert!(damage.any());
    let picture = core.picture(&damage).expect("a picture");
    assert_eq!(picture.terminal.screen().row_text(0), "hi");
    assert_eq!((picture.area, picture.cell), (area(400, 200), CELL));
    assert_eq!((picture.line, picture.focused), (2, false));
    // 12 points at 150 % are 24 pixels.
    assert!((picture.letters - 24.0).abs() < 0.001);
    assert!(!core.take_damage().any());
}

#[test]
fn the_wheel_moves_what_is_drawn_and_asks_for_a_frame() {
    let (mut core, _) = running(says(
        "\r\n\r\n\r\n\r\n\r\n\r\n\r\n\r\n\r\n\r\n\r\n\r\n\r\n\r\n\r\n",
    ));
    read(&mut core);
    draw(&mut core);
    assert_eq!(core.wheel(1.0, (100, 100), false), [WindowCommand::Redraw]);
    let damage = core.take_damage();
    assert_eq!(core.picture(&damage).expect("a picture").first, -3);
    assert_eq!(core.page_view(false), [WindowCommand::Redraw]);
    assert_eq!(core.wheel(-1.0, (100, 100), false), []);
}

#[test]
fn the_wheel_tells_the_program_the_cell_under_the_mouse_or_the_closest() {
    // What the program writes to ask for the mouse is read by the real parser
    // in the platform crate; here the screen is told directly.
    let (mut core, launcher) = running(Script::default());
    // The area starts at (16, 56), with 40 by 10 cells of 10 by 20.
    for (at, cell) in [
        ((16, 56), "1;1"),
        ((45, 99), "3;3"),
        ((0, 0), "1;1"),
        ((9000, 9000), "40;10"),
    ] {
        launcher.asked.borrow_mut().written.clear();
        core.ask_for_the_mouse(MouseTracking::Clicks);
        core.wheel(1.0, at, false);
        let sent = launcher.asked.borrow().written.clone();
        assert_eq!(sent, format!("\x1b[<64;{cell}M").into_bytes(), "{at:?}");
    }
}

mod editor;
mod pointing;
mod renaming;
mod search;
mod settings;
mod tabs;
mod zoom;
