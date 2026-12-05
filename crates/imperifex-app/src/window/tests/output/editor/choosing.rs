//! The blocks chosen with the keyboard and the mouse (P19).

use imperifex_domain::interpret::apply;
use imperifex_domain::sequence::Sequence;
use imperifex_domain::view::{Keys, Pointer};

use super::*;
use crate::testing::FakeHistory;

/// A shell that ran `commands`, each writing its name, and waits.
fn ran(commands: &[&str]) -> Core {
    let (mut core, _) = window(&FakeHistory::default(), powershell());
    core.fit(area(400, 640), area(400, 640), CELL, ms(0));
    let tab = core.output.tab_mut().expect("a shell");
    let terminal = tab.terminal_mut();
    let mark = |terminal: &mut _, parts: &[&[u8]]| apply(terminal, Sequence::Osc(parts));
    let line = |terminal: &mut imperifex_domain::terminal::Terminal, text: &str| {
        for character in text.chars() {
            apply(terminal, Sequence::Print(character));
        }
        terminal.screen_mut().carriage_return();
        terminal.screen_mut().line_feed();
    };
    for command in commands {
        mark(terminal, &[b"133", b"A"]);
        line(terminal, &format!("> {command}"));
        mark(terminal, &[b"133", b"C"]);
        line(terminal, command);
        mark(terminal, &[b"133", b"D", b"0", b"100"]);
    }
    mark(terminal, &[b"133", b"A"]);
    apply(terminal, Sequence::Print('>'));
    mark(terminal, &[b"133", b"B"]);
    wait(&mut core);
    core
}

fn pressed(key: NamedKey, ctrl: bool) -> KeyInput {
    KeyInput {
        key: Some(key),
        ctrl,
        ..KeyInput::default()
    }
}

fn chosen(core: &Core) -> Vec<bool> {
    let blocks = core.model().blocks;
    let ran = blocks.iter().filter(|block| block.ran.is_some());
    ran.map(|block| block.selected).collect()
}

fn click(core: &mut Core, place: usize, keys: Keys) {
    let block = core.model().blocks[place].clone();
    let at = Some((100, block.top + 1));
    let pointer = Pointer {
        position: at,
        keys,
        ..Pointer::default()
    };
    core.apply(Action::Output(Pointer {
        held_from: at,
        pressed: true,
        ..pointer
    }));
    core.apply(Action::Output(Pointer {
        released: true,
        ..pointer
    }));
}

#[test]
fn ctrl_with_the_arrows_goes_through_the_blocks_and_esc_lets_go_of_them() {
    let mut core = ran(&["a", "b"]);
    core.typed(&typed("x"));
    core.typed(&pressed(NamedKey::Up, true));
    assert_eq!(chosen(&core), [false, true]);
    core.typed(&pressed(NamedKey::Up, true));
    assert_eq!(chosen(&core), [true, false]);
    core.typed(&pressed(NamedKey::Escape, false));
    assert_eq!(chosen(&core), [false, false]);
    let editor = core.model().editor.expect("the editor");
    assert_eq!(editor.lines, ["x"], "what was written stays");
}

#[test]
fn with_shift_and_ctrl_several_are_chosen_and_copied_in_order() {
    let mut core = ran(&["a", "b", "c"]);
    let clipboard = FakeClipboard::default();
    core.use_clipboard(Box::new(clipboard.clone()));
    let keys = |shift, ctrl| Keys {
        shift,
        ctrl,
        alt: false,
    };
    click(&mut core, 0, Keys::default());
    click(&mut core, 2, keys(true, false));
    assert_eq!(chosen(&core), [true, true, true]);
    click(&mut core, 1, keys(false, true));
    assert_eq!(chosen(&core), [true, false, true]);
    let last = core.model().blocks[2].id;
    core.apply(Action::CopyBlock(last));
    assert_eq!(clipboard.text.borrow().as_deref(), Some("a\r\n\r\nc"));
}

#[test]
fn going_to_a_block_out_of_sight_moves_the_view_until_it_is_seen() {
    let names: Vec<String> = (0..30).map(|at| format!("n{at}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut core = ran(&names);
    let newest = core.model().blocks.last().expect("some").id;
    for _ in 0..25 {
        core.typed(&pressed(NamedKey::Up, true));
    }
    let blocks = core.model().blocks;
    let found = blocks.iter().find(|block| block.selected).expect("seen");
    assert!(found.head.is_some() && found.id < newest);
    // Writing goes back down.
    core.typed(&typed("x"));
    assert!(core.model().blocks.iter().any(|block| block.id == newest));
}
