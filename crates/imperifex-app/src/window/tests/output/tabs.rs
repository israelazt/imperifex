//! The tabs inside the window.

use imperifex_domain::view::Focus;
use imperifex_domain::view::MenuView;
use imperifex_domain::view::Pointer;
use std::time::Duration;

use std::cell::RefCell;
use std::rc::Rc;

use imperifex_domain::input::{KeyInput, NamedKey};
use imperifex_domain::ports::{Processes, Programs, PtyRead};
use imperifex_domain::processes::Listed;
use imperifex_domain::view::Action;

use super::*;
use crate::testing::FakeHistory;

/// What the fake shells, whose process is 4321, started.
#[derive(Clone, Default)]
struct Running(Rc<RefCell<Vec<&'static str>>>);

impl Processes for Running {
    fn list(&self) -> Result<Vec<Listed>, String> {
        let names = self.0.borrow();
        let under = names.iter().enumerate().map(|(at, name)| Listed {
            id: 9000 + u32::try_from(at).unwrap_or(0),
            parent: 4321,
            name: (*name).into(),
        });
        Ok(under.collect())
    }
}

struct NoPwsh;

impl Programs for NoPwsh {
    fn is_installed(&self, program: &str) -> bool {
        program != "pwsh.exe"
    }

    fn has_linux(&self) -> bool {
        true
    }
}

fn new_tab(core: &mut Core, launcher: &FakeLauncher, chosen: Option<&str>) -> Vec<WindowCommand> {
    core.new_tab(
        &Start {
            launcher,
            new_parser: &fake_parser,
            wake: no_wake(),
        },
        chosen,
    )
}

/// A window with a tab of the usual shell and one of `cmd`, which is seen.
pub(super) fn two_tabs() -> (Core, FakeLauncher) {
    let (mut core, launcher) = running(Script::default());
    assert_eq!(
        new_tab(&mut core, &launcher, Some("cmd")),
        [WindowCommand::Redraw]
    );
    (core, launcher)
}

fn seen(core: &Core) -> (Vec<String>, usize) {
    let model = core.model();
    (model.tabs, model.active_tab)
}

fn escape() -> KeyInput {
    KeyInput {
        key: Some(NamedKey::Escape),
        ..KeyInput::default()
    }
}

#[test]
fn a_new_tab_opens_the_shell_asked_for_with_the_size_that_fits_and_is_seen() {
    let (core, launcher) = two_tabs();
    let started = launcher.asked.borrow().started.clone();
    assert_eq!(started[1], ("cmd.exe".into(), 40, 10));
    let names = vec!["PowerShell".to_string(), "Command Prompt".into()];
    assert_eq!(seen(&core), (names, 1));
    assert_eq!(core.model().tab_profiles[1], "Command Prompt");
}

#[test]
fn a_tab_that_does_not_open_says_why_until_something_else_is_done() {
    let (mut core, _) = running(Script::default());
    let launcher = FakeLauncher {
        missing: vec!["cmd.exe"],
        ..FakeLauncher::default()
    };
    new_tab(&mut core, &launcher, Some("cmd"));
    assert_eq!(seen(&core).0.len(), 1);
    let warning = core.model().toast.expect("a warning");
    assert!(warning.contains("cmd.exe is not installed"), "{warning}");
    assert!(core.model().notice.is_empty());
    assert_eq!(core.typed(&escape()), [WindowCommand::Redraw]);
    assert_eq!(core.model().toast, None);
}

#[test]
fn going_from_one_to_another_goes_around_and_draws_it_all() {
    let (mut core, _) = two_tabs();
    draw(&mut core);
    assert_eq!(core.apply(Action::SelectTab(0)), [WindowCommand::Redraw]);
    assert_eq!(seen(&core).1, 0);
    assert!(core.take_damage().rows.iter().all(|&row| row));
    assert_eq!(core.apply(Action::SelectTab(0)), []);
    assert_eq!(core.next_tab(true), [WindowCommand::Redraw]);
    assert_eq!(seen(&core).1, 1);
    core.next_tab(false);
    assert_eq!(seen(&core).1, 0);
}

#[test]
fn what_is_typed_reaches_the_tab_seen_and_all_are_resized() {
    let (mut core, first) = running(Script::default());
    let second = FakeLauncher::default();
    new_tab(&mut core, &second, None);
    core.apply(Action::SelectTab(0));
    core.typed(&KeyInput {
        text: Some("x".into()),
        ..KeyInput::default()
    });
    assert_eq!(first.asked.borrow().written, b"x");
    assert!(second.asked.borrow().written.is_empty());
    core.fit(area(500, 300), area(500, 300), CELL, ms(10));
    assert_eq!(core.settle_size(ms(200)), [WindowCommand::Redraw]);
    for launcher in [first, second] {
        assert_eq!(launcher.asked.borrow().resized, [(50, 15)]);
    }
}

#[test]
fn closing_a_tab_leaves_the_others_and_closing_the_last_closes_the_window() {
    let (mut core, _) = two_tabs();
    assert_eq!(core.close_tab(0), [WindowCommand::Redraw]);
    assert_eq!(seen(&core), (vec!["Command Prompt".to_string()], 0));
    assert_eq!(core.close_active_tab(), [WindowCommand::Close]);
}

#[test]
fn closing_the_tab_seen_shows_the_one_that_takes_its_place() {
    let (mut core, launcher) = two_tabs();
    new_tab(&mut core, &launcher, None);
    core.apply(Action::SelectTab(1));
    core.apply(Action::CloseTab(1));
    assert_eq!(seen(&core).1, 1);
    core.apply(Action::CloseTab(1));
    assert_eq!(seen(&core), (vec!["PowerShell".to_string()], 0));
}

#[test]
fn a_tab_with_something_running_is_closed_only_when_asked_twice() {
    let (mut core, _) = two_tabs();
    let processes = Running::default();
    processes.0.borrow_mut().push("node.exe");
    core.watch_processes(Box::new(processes));
    assert_eq!(core.close_tab(0), [WindowCommand::Redraw]);
    // It is gone to, so that what is closed is seen.
    assert_eq!(seen(&core).1, 0);
    let warning = core.model().toast.expect("a warning");
    assert!(warning.contains("node will end."), "{warning}");
    // Anything else done is a no.
    core.typed(&escape());
    assert_eq!(core.model().toast, None);
    core.close_tab(0);
    assert_eq!(seen(&core).0.len(), 2);
    core.close_tab(0);
    assert_eq!(seen(&core).0.len(), 1);
}

#[test]
fn the_window_with_something_running_is_closed_only_when_asked_twice() {
    let (mut core, _) = two_tabs();
    assert_eq!(core.quit(), [WindowCommand::Close], "nothing runs");
    let processes = Running::default();
    processes.0.borrow_mut().push("ping.exe");
    core.watch_processes(Box::new(processes));
    assert_eq!(core.apply(Action::Close), [WindowCommand::Redraw]);
    let warning = core.model().toast.expect("a warning");
    assert!(warning.contains("(2)"), "{warning}");
    assert_eq!(core.quit(), [WindowCommand::Close]);
}

#[test]
fn a_shell_that_ends_in_a_tab_not_seen_takes_only_its_tab() {
    let leaves = Script {
        leaves: Some(0),
        ..Script::default()
    };
    let (mut core, _) = running(leaves);
    new_tab(&mut core, &FakeLauncher::default(), Some("cmd"));
    read(&mut core);
    draw(&mut core);
    // Its console was closed; now its output ends.
    assert_eq!(read(&mut core), [WindowCommand::Redraw]);
    assert_eq!(seen(&core), (vec!["Command Prompt".to_string()], 0));
}

#[test]
fn a_tab_not_seen_is_read_even_while_a_frame_is_awaited() {
    let (mut core, _) = running(Script {
        output: vec![PtyRead::Nothing, data("b")],
        ..Script::default()
    });
    new_tab(&mut core, &FakeLauncher::running(says("a")), None);
    assert_eq!(read(&mut core), [WindowCommand::Redraw]);
    assert_eq!(read(&mut core), [], "only the one not seen was read");
    core.apply(Action::SelectTab(0));
    let damage = core.take_damage();
    let picture = core.picture(&damage).expect("a picture");
    assert_eq!(picture.terminal.screen().row_text(0), "b");
}

#[test]
fn each_tab_keeps_what_is_being_written_in_its_editor() {
    let history = FakeHistory::default();
    let appearance = FakeAppearance::dark(true);
    let settings = Settings {
        shell: Some("powershell".into()),
        ..Settings::default()
    };
    let mut core = Core::new(settings, Language::English, Box::new(appearance));
    core.keep_history(Box::new(history));
    core.resized((800, 600), false);
    core.fit(area(400, 200), area(400, 200), CELL, ms(0));
    let launcher = FakeLauncher::default();
    assert!(open(&mut core, &launcher));
    let wait = |core: &mut Core| {
        let tab = core.output.tab_mut().expect("a shell");
        tab.terminal_mut().shell =
            imperifex_domain::shell_state::ShellState::Waiting(vec!["PS>".into()]);
    };
    let write = |core: &mut Core, text: &str| {
        core.typed(&KeyInput {
            text: Some(text.into()),
            ..KeyInput::default()
        });
    };
    let written = |core: &Core| core.model().editor.expect("the editor").lines;
    wait(&mut core);
    write(&mut core, "uno");
    new_tab(&mut core, &launcher, None);
    wait(&mut core);
    assert_eq!(written(&core), [""]);
    write(&mut core, "dos");
    core.next_tab(false);
    assert_eq!(written(&core), ["uno"]);
    core.next_tab(false);
    assert_eq!(written(&core), ["dos"]);
    core.close_active_tab();
    assert_eq!(written(&core), ["uno"]);
}

#[test]
fn the_menu_lists_what_is_installed_and_choosing_asks_for_that_shell() {
    let (mut core, _) = running(Script::default());
    core.use_programs(Box::new(NoPwsh));
    assert_eq!(core.model().menu, None);
    core.apply(Action::ToggleMenu);
    let names = ["Windows PowerShell", "Command Prompt", "WSL"].map(String::from);
    let expected = MenuView::Profiles(names.to_vec());
    assert_eq!(core.model().menu, Some(expected));
    let asked = core.apply(Action::NewTab(Some(1)));
    assert_eq!(asked, [WindowCommand::OpenTab(Some("cmd"))]);
    assert_eq!(core.model().menu, None);
    let asked = core.apply(Action::NewTab(None));
    assert_eq!(asked, [WindowCommand::OpenTab(None)]);
}

#[test]
fn only_one_menu_of_the_header_is_open_at_a_time() {
    let (mut core, _) = running(Script::default());
    core.apply(Action::ToggleHiddenTabs);
    assert_eq!(core.model().menu, Some(MenuView::HiddenTabs));
    core.apply(Action::ToggleMenu);
    assert!(matches!(core.model().menu, Some(MenuView::Profiles(_))));
    core.apply(Action::ToggleHiddenTabs);
    assert_eq!(core.model().menu, Some(MenuView::HiddenTabs));
    core.apply(Action::ToggleHiddenTabs);
    assert_eq!(core.model().menu, None);
}

#[test]
fn escape_only_closes_the_menu() {
    let (mut core, launcher) = running(Script::default());
    core.apply(Action::ToggleMenu);
    assert_eq!(core.typed(&escape()), [WindowCommand::Redraw]);
    assert_eq!(core.model().menu, None);
    assert!(launcher.asked.borrow().written.is_empty());
}

#[test]
fn a_notice_goes_by_itself_and_with_it_what_it_asked() {
    let (mut core, _) = two_tabs();
    let processes = Running::default();
    processes.0.borrow_mut().push("node.exe");
    core.watch_processes(Box::new(processes));
    let at = Duration::from_millis;
    core.close_tab(0);
    assert!(core.age_notice(at(1000)).is_empty());
    assert_eq!(core.notice_ends_in(at(1600)), Some(at(2000)));
    assert!(core.age_notice(at(3500)).is_empty());
    assert!(core.model().toast.is_some());
    assert_eq!(core.age_notice(at(3600)), [WindowCommand::Redraw]);
    assert_eq!(core.model().toast, None);
    assert_eq!(core.notice_ends_in(at(3600)), None);
    // Asked again, it is not yet a yes.
    core.close_tab(0);
    assert_eq!(seen(&core).0.len(), 2);
}

fn key(named: NamedKey) -> KeyInput {
    KeyInput {
        key: Some(named),
        ..KeyInput::default()
    }
}

#[test]
fn f6_goes_to_the_header_where_arrows_move_and_escape_comes_back() {
    let (mut core, launcher) = two_tabs();
    assert_eq!(
        core.typed(&key(NamedKey::Function(6))),
        [WindowCommand::Redraw]
    );
    assert_eq!(core.model().focus, Focus::Tab);
    // The second is seen: to the first, around to the buttons, and on.
    core.typed(&key(NamedKey::Left));
    assert_eq!((core.model().focus, seen(&core).1), (Focus::Tab, 0));
    core.typed(&key(NamedKey::Left));
    assert_eq!(core.model().focus, Focus::Close);
    for expected in [Focus::Tab, Focus::Tab, Focus::AddTab, Focus::Minimize] {
        core.typed(&key(NamedKey::Right));
        assert_eq!(core.model().focus, expected);
    }
    assert_eq!(core.typed(&key(NamedKey::Enter)), [WindowCommand::Minimize]);
    core.typed(&key(NamedKey::Escape));
    assert_eq!(core.model().focus, Focus::Terminal);
    assert!(
        launcher.asked.borrow().written.is_empty(),
        "nothing reached it"
    );
}

#[test]
fn a_press_of_the_mouse_takes_the_keyboard_back_to_the_terminal() {
    let (mut core, _) = two_tabs();
    core.typed(&key(NamedKey::Function(6)));
    let moved = Pointer {
        position: Some((5, 5)),
        ..Pointer::default()
    };
    core.apply(Action::Output(moved));
    assert_eq!(core.model().focus, Focus::Tab);
    let asked = core.apply(Action::SelectTab(0));
    assert!(asked.contains(&WindowCommand::Redraw));
    assert_eq!(core.model().focus, Focus::Terminal);
}
