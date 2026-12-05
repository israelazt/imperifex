//! The command editor inside the window. The marks a shell writes are read by
//! the real parser and the domain; here the terminal is told what it waits for.

use imperifex_domain::input::{KeyInput, NamedKey};
use imperifex_domain::interpret::apply;
use imperifex_domain::sequence::Sequence;
use imperifex_domain::shell_state::ShellState;
use imperifex_domain::terminal::MouseTracking;
use imperifex_domain::view::Pointer;

mod choosing;
mod counting;
mod running;

use super::*;
use crate::testing::{FakeClipboard, FakeFolders, FakeHistory};

fn typed(text: &str) -> KeyInput {
    KeyInput {
        text: Some(text.into()),
        ..KeyInput::default()
    }
}

fn key(key: NamedKey, shift: bool) -> KeyInput {
    KeyInput {
        key: Some(key),
        shift,
        ..KeyInput::default()
    }
}

fn enter() -> KeyInput {
    key(NamedKey::Enter, false)
}

/// A window with `PowerShell` and the integration, and room for 40 by 10.
fn window(history: &FakeHistory, settings: Settings) -> (Core, FakeLauncher) {
    let appearance = FakeAppearance::dark(true);
    let mut core = Core::new(settings, Language::English, Box::new(appearance));
    core.keep_history(Box::new(history.clone()));
    core.resized((800, 600), false);
    core.fit(area(400, 200), area(400, 200), CELL, ms(0));
    let launcher = FakeLauncher::default();
    assert!(open(&mut core, &launcher));
    (core, launcher)
}

fn powershell() -> Settings {
    Settings {
        shell: Some("powershell".into()),
        ..Settings::default()
    }
}

/// The shell wrote its prompt and waits.
fn wait(core: &mut Core) {
    let tab = core.output.tab_mut().expect("a shell");
    tab.terminal_mut().shell = ShellState::Waiting(vec!["PS>".into()]);
}

fn waiting(history: &FakeHistory) -> (Core, FakeLauncher) {
    let (mut core, launcher) = window(history, powershell());
    wait(&mut core);
    (core, launcher)
}

fn sent(launcher: &FakeLauncher) -> String {
    String::from_utf8_lossy(&launcher.asked.borrow().written).into_owned()
}

#[test]
fn the_editor_is_shown_only_while_the_shell_waits_and_nothing_took_the_screen_or_the_mouse() {
    let (mut core, _) = window(&FakeHistory::default(), powershell());
    assert_eq!(core.model().editor, None, "it has said nothing yet");
    wait(&mut core);
    let shown = core.model().editor.expect("the editor");
    assert_eq!(shown.prompt, ["PS>"]);
    assert_eq!((shown.lines, shown.letters), (vec![String::new()], 16));
    let tab = core.output.tab_mut().expect("a shell");
    tab.terminal_mut().modes.mouse = MouseTracking::Clicks;
    assert_eq!(core.model().editor, None);
    let tab = core.output.tab_mut().expect("a shell");
    tab.terminal_mut().modes.mouse = MouseTracking::Off;
    tab.terminal_mut().enter_alternate_screen();
    assert_eq!(core.model().editor, None);
}

#[test]
fn what_is_typed_stays_in_the_editor_until_enter_sends_it_whole() {
    let history = FakeHistory::default();
    let (mut core, launcher) = waiting(&history);
    for text in ["e", "c", "h", "o"] {
        assert_eq!(core.typed(&typed(text)), [WindowCommand::Redraw]);
    }
    assert_eq!(sent(&launcher), "", "nothing reached the shell");
    assert_eq!(core.model().editor.expect("shown").lines, ["echo"]);
    assert_eq!(core.typed(&enter()), [WindowCommand::Redraw]);
    assert_eq!(sent(&launcher), "echo\r");
    // The shell runs it: from now on keys are its own.
    assert_eq!(core.model().editor, None);
    core.typed(&typed("y"));
    assert_eq!(sent(&launcher), "echo\ry");
    assert_eq!(history.added(), [("powershell".into(), "echo\n".into())]);
}

#[test]
fn an_empty_enter_gets_another_prompt_and_what_starts_with_a_space_is_not_kept() {
    let history = FakeHistory::default();
    let (mut core, launcher) = waiting(&history);
    core.typed(&enter());
    assert!(core.model().editor.is_some(), "it is still waiting");
    core.typed(&typed(" secret"));
    core.typed(&enter());
    assert_eq!(sent(&launcher), "\r secret\r");
    assert!(history.added().is_empty());
}

#[test]
fn the_history_of_the_profile_suggests_and_comes_back_with_up() {
    let history = FakeHistory::holding("git status\ngit push\n");
    let (mut core, _) = waiting(&history);
    core.typed(&typed("git s"));
    assert_eq!(core.model().editor.expect("shown").suggestion, "tatus");
    core.typed(&key(NamedKey::Escape, false));
    core.typed(&key(NamedKey::Up, false));
    assert_eq!(core.model().editor.expect("shown").lines, ["git push"]);
}

#[test]
fn several_lines_reach_powershell_with_shift_enter_between_them() {
    let (mut core, launcher) = waiting(&FakeHistory::default());
    core.typed(&typed("a"));
    core.typed(&key(NamedKey::Enter, true));
    core.typed(&typed("b"));
    assert_eq!(core.model().editor.expect("shown").lines, ["a", "b"]);
    core.typed(&enter());
    let found = sent(&launcher);
    assert!(found.starts_with("a\x1b[13;28;13;1;16;1_"), "{found:?}");
    assert!(found.ends_with("b\r"));
}

#[test]
fn ctrl_c_with_nothing_written_interrupts_the_shell() {
    let (mut core, launcher) = waiting(&FakeHistory::default());
    core.typed(&typed("x"));
    core.typed(&typed("\u{3}"));
    assert_eq!(sent(&launcher), "");
    core.typed(&typed("\u{3}"));
    assert_eq!(sent(&launcher), "\x03");
}

#[test]
fn turned_off_the_keys_go_to_the_shell_and_turned_on_the_text_is_still_there() {
    let (mut core, launcher) = waiting(&FakeHistory::default());
    core.typed(&typed("half"));
    assert_eq!(core.toggle_editor(), [WindowCommand::Redraw]);
    assert_eq!(core.model().editor, None);
    core.typed(&typed("direct"));
    assert_eq!(sent(&launcher), "direct");
    core.toggle_editor();
    assert_eq!(core.model().editor.expect("shown").lines, ["half"]);
}

#[test]
fn without_the_integration_or_with_the_editor_off_in_the_settings_there_is_none() {
    let without = Settings {
        shell_integration: false,
        ..powershell()
    };
    let off = Settings {
        command_editor: false,
        ..powershell()
    };
    for settings in [without, off] {
        let (mut core, _) = window(&FakeHistory::default(), settings);
        wait(&mut core);
        assert_eq!(core.model().editor, None);
    }
}

#[test]
fn with_the_editor_the_output_ends_where_its_room_does_without_the_prompts_row() {
    let (mut core, _) = window(&FakeHistory::default(), powershell());
    let tab = core.output.tab_mut().expect("a shell");
    // Two lines of output and the prompt under them, on the third row.
    let screen = tab.terminal_mut().screen_mut();
    for _ in 0..2 {
        screen.print('o');
        screen.carriage_return();
        screen.line_feed();
    }
    screen.print('>');
    wait(&mut core);
    // The editor leaves room for 5 rows of 20, from 56 to 156.
    core.fit(area(400, 200), area(400, 100), CELL, ms(0));
    let damage = core.take_damage();
    let picture = core.picture(&damage).expect("a picture");
    assert_eq!(picture.first, 0);
    let expected = Rect {
        y: 116,
        height: 40,
        ..area(400, 100)
    };
    assert_eq!(picture.area, expected);
    // While a command runs, the cursor's row is drawn too.
    let tab = core.output.tab_mut().expect("a shell");
    tab.terminal_mut().shell = ShellState::Running;
    core.fit(area(400, 200), area(400, 200), CELL, ms(0));
    let picture = core.picture(&damage).expect("a picture");
    assert_eq!((picture.area.y, picture.area.height), (196, 60));
}

#[test]
fn a_paste_is_written_in_the_editor_and_runs_nothing() {
    let (mut core, launcher) = waiting(&FakeHistory::default());
    core.use_clipboard(Box::new(FakeClipboard::holding("a\r\nb\r\n")));
    assert_eq!(core.paste(), [WindowCommand::Redraw]);
    assert_eq!(core.model().editor.expect("shown").lines, ["a", "b"]);
    assert_eq!(sent(&launcher), "");
}

#[test]
fn several_lines_into_a_program_warn_and_go_only_if_pasted_again() {
    let (mut core, launcher) = window(&FakeHistory::default(), powershell());
    core.use_clipboard(Box::new(FakeClipboard::holding("a\nb")));
    assert_eq!(core.paste(), [WindowCommand::Redraw]);
    assert_eq!(sent(&launcher), "");
    let warning = core.model().toast.expect("a warning");
    assert!(warning.contains('2'), "{warning}");
    // Anything else typed is a no: it is asked again.
    core.typed(&typed("x"));
    assert_eq!(core.model().toast, None);
    core.paste();
    assert_eq!(sent(&launcher), "x");
    core.paste();
    assert_eq!(sent(&launcher), "xa\rb");
    assert_eq!(core.model().toast, None);
}

#[test]
fn a_click_in_the_editor_moves_its_cursor() {
    let (mut core, _) = waiting(&FakeHistory::default());
    core.typed(&typed("hola"));
    let place = Action::PlaceCursor { line: 0, column: 1 };
    assert_eq!(core.apply(place), [WindowCommand::Redraw]);
    assert_eq!(core.model().editor.expect("shown").cursor, (0, 1));
}

#[test]
fn tab_completes_the_paths_of_the_shells_folder_without_reaching_the_shell() {
    let (mut core, launcher) = waiting(&FakeHistory::default());
    let there = vec![("src", true), ("setup.md", false)];
    core.use_folders(Box::new(FakeFolders(vec![("C:\\app\\", there)])));
    let tab = core.output.tab_mut().expect("a shell");
    tab.terminal_mut().folder = Some("C:\\app".into());
    core.typed(&typed("cat s"));
    let press = key(NamedKey::Tab, false);
    assert_eq!(core.typed(&press), [WindowCommand::Redraw]);
    assert_eq!(core.model().editor.expect("shown").lines, ["cat setup.md"]);
    core.typed(&press);
    assert_eq!(core.model().editor.expect("shown").lines, ["cat src\\"]);
    core.typed(&typed(" zz"));
    assert_eq!(core.typed(&press), [], "nothing starts so");
    assert_eq!(sent(&launcher), "");
}

#[test]
fn what_tab_would_write_is_said_before_it_is_pressed() {
    let (mut core, _) = waiting(&FakeHistory::default());
    let there = vec![("src", true), ("setup.md", false)];
    core.use_folders(Box::new(FakeFolders(vec![("C:\\app\\", there)])));
    let tab = core.output.tab_mut().expect("a shell");
    tab.terminal_mut().folder = Some("C:\\app".into());
    let said = |core: &Core| core.model().editor.expect("shown").completion;
    core.typed(&typed("cat s"));
    assert_eq!(said(&core).as_deref(), Some("setup.md"));
    core.typed(&key(NamedKey::Tab, false));
    assert_eq!(said(&core), None, "it goes through them now");
    core.typed(&typed(" "));
    assert_eq!(said(&core), None, "there is no word");
}

/// A shell that ran `ls`, which wrote two lines, and waits again.
fn ran_ls(history: &FakeHistory) -> Core {
    let (mut core, _) = window(history, powershell());
    let tab = core.output.tab_mut().expect("a shell");
    let terminal = tab.terminal_mut();
    for (marks, text) in [
        (&["A"][..], "> ls"),
        (&["C"][..], "one"),
        (&[][..], "two"),
        (&["D", "0", "100"][..], ""),
        (&["A"][..], "> "),
    ] {
        if !marks.is_empty() {
            let mut parts: Vec<&[u8]> = vec![b"133"];
            parts.extend(marks.iter().map(|part| part.as_bytes()));
            apply(terminal, Sequence::Osc(&parts));
        }
        for character in text.chars() {
            apply(terminal, Sequence::Print(character));
        }
        if marks.first() != Some(&"A") || text != "> " {
            let screen = terminal.screen_mut();
            if !text.is_empty() {
                screen.carriage_return();
                screen.line_feed();
            }
        }
    }
    wait(&mut core);
    core.take_damage();
    core
}

#[test]
fn each_command_in_view_is_a_block_that_can_be_chosen_and_copied() {
    let mut core = ran_ls(&FakeHistory::default());
    let clipboard = FakeClipboard::default();
    core.use_clipboard(Box::new(clipboard.clone()));
    let blocks = core.model().blocks;
    assert_eq!(blocks.len(), 1, "the one waiting is in the editor");
    let ran = blocks[0].ran.clone().expect("it ran");
    assert_eq!((ran.code, ran.took.as_deref()), (0, Some("0.1 s")));
    let command = blocks[0].command.expect("its command");
    // Four columns of 40 are written.
    // Over its command, its padding and the row that says of it; with nothing
    // before it there is no line to set it apart.
    assert_eq!((command.y, command.free), (blocks[0].top + 56, 360));
    assert!(!blocks[0].divided);
    let id = blocks[0].id;
    let on_it = (blocks[0].top + 1, 100);
    click(&mut core, (on_it.1, on_it.0));
    assert!(core.model().blocks[0].selected);
    assert_eq!(core.apply(Action::CopyBlock(id)), [WindowCommand::Redraw]);
    assert_eq!(core.model().toast.as_deref(), Some("Output copied"));
    let copied = clipboard.text.borrow().clone();
    assert_eq!(copied.as_deref(), Some("one\r\ntwo"));
    let top = core.model().blocks[0].top;
    click(&mut core, (on_it.1, top + 1));
    assert!(!core.model().blocks[0].selected);
}

/// The left button goes down and up at `place`.
fn click(core: &mut Core, place: (i32, i32)) {
    let pointer = Pointer {
        position: Some(place),
        ..Pointer::default()
    };
    core.apply(Action::Output(Pointer {
        held_from: Some(place),
        pressed: true,
        ..pointer
    }));
    core.apply(Action::Output(Pointer {
        released: true,
        ..pointer
    }));
}

#[test]
fn there_are_no_blocks_with_a_program_on_the_whole_screen() {
    let mut core = ran_ls(&FakeHistory::default());
    let tab = core.output.tab_mut().expect("a shell");
    tab.terminal_mut().enter_alternate_screen();
    assert!(core.model().blocks.is_empty());
}

#[test]
fn a_command_is_repeated_only_while_the_shell_waits_for_one() {
    let mut core = ran_ls(&FakeHistory::default());
    let id = core.model().blocks[0].id;
    assert!(!core.model().blocks[0].facts.repeatable);
    let tab = core.output.tab_mut().expect("a shell");
    tab.terminal_mut().blocks.keep_command(id, "ls".into());
    assert!(core.model().blocks[0].facts.repeatable);
    assert_eq!(core.apply(Action::RepeatBlock(id)), [WindowCommand::Redraw]);
    let tab = core.output.tab().expect("a shell");
    assert_eq!(tab.sent.as_deref(), Some("ls"));
    // It runs now: nothing waits for a command.
    assert_eq!(core.apply(Action::RepeatBlock(id)), [WindowCommand::Redraw]);
    let said = core.model().toast.expect("said");
    assert!(said.contains("cannot be repeated"), "{said}");
}
