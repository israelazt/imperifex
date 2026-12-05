//! The keyboard on the header (P13): `F6` goes to it and back, the arrows or
//! `Tab` go from a control to the next, `Enter` or the space bar press it and
//! `Esc` goes back to the terminal. What has no place is not gone to.

use imperifex_domain::input::{KeyInput, NamedKey};
use imperifex_domain::view::{Action, Focus};

use super::{redraw_if, Core, WindowCommand};

/// The buttons of the window, after the tabs and `+`.
const BUTTONS: [Focus; 3] = [Focus::Minimize, Focus::Maximize, Focus::Close];

impl Core {
    /// What a key does while the header has the keyboard, or to give it to it;
    /// `None` if it is not the header's.
    pub(super) fn key_on_header(&mut self, input: &KeyInput) -> Option<Vec<WindowCommand>> {
        let plain = !input.ctrl && !input.alt;
        if input.key == Some(NamedKey::Function(6)) && plain {
            return self.go_to_header_or_back();
        }
        if self.focus == Focus::Terminal || (input.key.is_none() && input.text.is_none()) {
            return None;
        }
        // A shortcut is for what it always is, from the terminal.
        if !plain {
            self.focus = Focus::Terminal;
            return None;
        }
        let space = input.text.as_deref() == Some(" ");
        Some(match input.key {
            Some(NamedKey::Escape) => {
                self.focus = Focus::Terminal;
                redraw_if(true)
            }
            Some(NamedKey::Left) => self.move_in_header(true),
            Some(NamedKey::Right) => self.move_in_header(false),
            Some(NamedKey::Tab) => self.move_in_header(input.shift),
            Some(NamedKey::Enter) => self.press_focused(),
            _ if space => self.press_focused(),
            // Nothing is written behind the user's back.
            _ => Vec::new(),
        })
    }

    fn go_to_header_or_back(&mut self) -> Option<Vec<WindowCommand>> {
        if self.focus != Focus::Terminal {
            self.focus = Focus::Terminal;
            return Some(redraw_if(true));
        }
        let tab = self.output.tab();
        // On the whole screen the keys are the program's.
        if tab.is_some_and(|tab| tab.terminal().on_alternate_screen()) {
            return None;
        }
        self.focus = if self.output.tabs.is_empty() {
            Focus::Minimize
        } else {
            Focus::Tab
        };
        Some(redraw_if(true))
    }

    /// To the control before or after, around the ends. Going from tab to tab
    /// shows each, so that the one with the keyboard is always in sight.
    fn move_in_header(&mut self, back: bool) -> Vec<WindowCommand> {
        let tabs = self.output.tabs.len();
        // The tabs and `+`, when there are tabs.
        let before = if tabs == 0 { 0 } else { tabs + 1 };
        let count = before + BUTTONS.len();
        let at = match self.focus {
            Focus::Terminal | Focus::Tab => self.output.active,
            Focus::AddTab => tabs,
            button => before + BUTTONS.iter().position(|&one| one == button).unwrap_or(0),
        };
        let next = (at + if back { count - 1 } else { 1 }) % count;
        self.focus = match next.checked_sub(before) {
            Some(button) => BUTTONS[button],
            None if next == tabs => Focus::AddTab,
            None => {
                self.switch_to(next);
                Focus::Tab
            }
        };
        redraw_if(true)
    }

    fn press_focused(&mut self) -> Vec<WindowCommand> {
        match self.focus {
            Focus::Terminal => Vec::new(),
            Focus::Tab => {
                self.focus = Focus::Terminal;
                redraw_if(true)
            }
            Focus::AddTab => {
                self.focus = Focus::Terminal;
                let mut commands = self.asked_for_tab(None);
                commands.push(WindowCommand::Redraw);
                commands
            }
            Focus::Minimize => vec![WindowCommand::Minimize],
            Focus::Maximize => vec![WindowCommand::SetMaximized(!self.maximized)],
            // It stays on it: pressed again, it confirms.
            Focus::Close => self.quit(),
        }
    }

    /// A press of the mouse takes the keyboard back to the terminal; `true` if
    /// it was elsewhere.
    pub(super) fn leave_header(&mut self, action: &Action) -> bool {
        let moves = matches!(action, Action::Output(pointer) if !pointer.pressed);
        !moves && std::mem::take(&mut self.focus) != Focus::Terminal
    }
}
