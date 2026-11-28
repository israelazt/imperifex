//! What the mouse did, as the bytes a program that asked to be told reads: in
//! digits (SGR) or in the old way, one byte each.

use crate::terminal::{Modes, MouseTracking};
use crate::view::{Button, Keys};

/// The furthest place the old kind of report can name, counted from 0.
const FURTHEST_OLD: u16 = 222;
/// Added to the button's number for a move.
const MOVE: u8 = 32;
/// The number of no button: a move without one, and any release the old way.
const NONE: u8 = 3;

/// What there is to tell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Told {
    Press(Button),
    Release(Button),
    /// The pointer went to another cell, with a button held or none.
    Move(Option<Button>),
    /// One notch of the wheel.
    Wheel {
        up: bool,
    },
}

fn number(button: Button) -> u8 {
    match button {
        Button::Left => 0,
        Button::Middle => 1,
        Button::Right => 2,
    }
}

fn wanted(told: Told, tracking: MouseTracking) -> bool {
    match told {
        Told::Press(_) | Told::Release(_) | Told::Wheel { .. } => tracking != MouseTracking::Off,
        Told::Move(Some(_)) => {
            matches!(tracking, MouseTracking::Drags | MouseTracking::Moves)
        }
        Told::Move(None) => tracking == MouseTracking::Moves,
    }
}

/// The report of `told` on the cell `at` (column and row, from 0) with `keys`
/// held; `None` if the program did not ask to be told that. `Shift` is never
/// said: with it the mouse is the window's.
pub fn report(told: Told, at: (u16, u16), keys: Keys, modes: Modes) -> Option<Vec<u8>> {
    if !wanted(told, modes.mouse) {
        return None;
    }
    let held = 8 * u8::from(keys.alt) + 16 * u8::from(keys.ctrl);
    let code = held
        + match told {
            Told::Press(button) => number(button),
            // Only the digits say which button went up.
            Told::Release(button) if modes.mouse_digits => number(button),
            Told::Release(_) => NONE,
            Told::Move(button) => MOVE + button.map_or(NONE, number),
            Told::Wheel { up } => 64 + u8::from(!up),
        };
    Some(if modes.mouse_digits {
        let (column, row) = (u32::from(at.0) + 1, u32::from(at.1) + 1);
        let end = if matches!(told, Told::Release(_)) {
            'm'
        } else {
            'M'
        };
        format!("\x1b[<{code};{column};{row}{end}").into_bytes()
    } else {
        // 32 is added to each, and places count from 1.
        let place = |at: u16| u8::try_from(at.min(FURTHEST_OLD) + 33).unwrap_or(u8::MAX);
        vec![0x1B, b'[', b'M', code + 32, place(at.0), place(at.1)]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(told: Told, tracking: MouseTracking, digits: bool, keys: Keys) -> Option<Vec<u8>> {
        let modes = Modes {
            mouse: tracking,
            mouse_digits: digits,
            ..Modes::default()
        };
        report(told, (9, 4), keys, modes)
    }

    fn digits(told: Told, keys: Keys) -> Vec<u8> {
        said(told, MouseTracking::Moves, true, keys).expect("a report")
    }

    #[test]
    fn in_digits_each_button_has_its_number_and_a_release_ends_in_a_small_m() {
        let none = Keys::default();
        assert_eq!(digits(Told::Press(Button::Left), none), b"\x1b[<0;10;5M");
        assert_eq!(digits(Told::Release(Button::Right), none), b"\x1b[<2;10;5m");
        assert_eq!(
            digits(Told::Move(Some(Button::Middle)), none),
            b"\x1b[<33;10;5M"
        );
        assert_eq!(digits(Told::Move(None), none), b"\x1b[<35;10;5M");
        let held = Keys {
            shift: true,
            ctrl: true,
            alt: true,
        };
        assert_eq!(digits(Told::Press(Button::Left), held), b"\x1b[<24;10;5M");
    }

    #[test]
    fn the_old_way_does_not_say_which_button_went_up() {
        let found = said(
            Told::Release(Button::Right),
            MouseTracking::Clicks,
            false,
            Keys::default(),
        );
        assert_eq!(found, Some(vec![0x1B, b'[', b'M', 35, 42, 37]));
    }

    #[test]
    fn a_program_is_told_only_what_it_asked_for() {
        use MouseTracking::{Clicks, Drags, Moves, Off};
        let asked = |told, tracking| said(told, tracking, true, Keys::default()).is_some();
        let press = Told::Press(Button::Left);
        let drag = Told::Move(Some(Button::Left));
        let hover = Told::Move(None);
        for (tracking, expected) in [
            (Off, [false, false, false]),
            (Clicks, [true, false, false]),
            (Drags, [true, true, false]),
            (Moves, [true, true, true]),
        ] {
            let found = [press, drag, hover].map(|told| asked(told, tracking));
            assert_eq!(found, expected, "{tracking:?}");
        }
    }
}
