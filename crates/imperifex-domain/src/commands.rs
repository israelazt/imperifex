//! What the program can be asked to do: each with its name, the keys that ask
//! for it and when it can be done. The keys are written only here: the window
//! reads them from this list, and so does whoever shows them.

use crate::i18n::command_names::{self, Text as Name};
use crate::i18n::{text, Language, Text};
use crate::input::NamedKey;

pub mod matching;

/// A thing the program does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    PageBack,
    PageForward,
    Paste,
    Copy,
    NextTab,
    PreviousTab,
    Settings,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    ToggleEditor,
    Search,
    NewTab,
    CloseTab,
}

/// The key of a shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key<'a> {
    Named(NamedKey),
    /// What the key writes by itself, such as `v` or `,`.
    Character(&'a str),
}

/// Whether a modifier has to be held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Held {
    Yes,
    No,
    Either,
}

impl Held {
    fn takes(self, held: bool) -> bool {
        match self {
            Self::Yes => held,
            Self::No => !held,
            Self::Either => true,
        }
    }
}

/// Keys that ask for a command.
struct Chord {
    key: Key<'static>,
    ctrl: Held,
    shift: Held,
    alt: Held,
}

/// With `Ctrl`, and without `Alt`: with `AltGr`, which Windows gives as both, a
/// key writes.
const fn ctrl(key: Key<'static>, shift: Held) -> Chord {
    Chord {
        key,
        ctrl: Held::Yes,
        shift,
        alt: Held::No,
    }
}

/// A key that is not text, with that one modifier, whatever else is held.
const fn with(key: NamedKey, ctrl: Held, shift: Held) -> Chord {
    Chord {
        key: Key::Named(key),
        ctrl,
        shift,
        alt: Held::Either,
    }
}

const fn letter(character: &'static str, shift: Held) -> Chord {
    ctrl(Key::Character(character), shift)
}

/// What is there when a command is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct State {
    pub tabs: usize,
    pub selection: bool,
    /// The shell of the tab seen can take the command editor.
    pub integrated: bool,
}

impl Command {
    /// In the order in which their keys are looked for: the first that takes
    /// a key has it.
    pub const ALL: [Self; 14] = [
        Self::PageBack,
        Self::PageForward,
        Self::Paste,
        Self::Copy,
        Self::NextTab,
        Self::PreviousTab,
        Self::Settings,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::ZoomReset,
        Self::ToggleEditor,
        Self::Search,
        Self::NewTab,
        Self::CloseTab,
    ];

    pub fn name(self, language: Language) -> &'static str {
        let key = match self {
            Self::PageBack => Name::PageBack,
            Self::PageForward => Name::PageForward,
            Self::Paste => Name::Paste,
            Self::Copy => Name::Copy,
            Self::NextTab => Name::NextTab,
            Self::PreviousTab => Name::PreviousTab,
            Self::Settings => Name::Settings,
            Self::ZoomIn => Name::ZoomIn,
            Self::ZoomOut => Name::ZoomOut,
            Self::ZoomReset => Name::ZoomReset,
            Self::ToggleEditor => Name::Editor,
            Self::Search => Name::Search,
            Self::NewTab => Name::NewTab,
            Self::CloseTab => Name::CloseTab,
        };
        command_names::text(language, key)
    }

    /// The keys that ask for it; the first ones are those shown.
    fn chords(self) -> &'static [Chord] {
        use Held::{Either, Yes};
        use NamedKey::{Insert, PageDown, PageUp, Tab};
        match self {
            Self::PageBack => const { &[with(PageUp, Either, Yes)] },
            Self::PageForward => const { &[with(PageDown, Either, Yes)] },
            Self::Paste => const { &[letter("v", Either), with(Insert, Either, Yes)] },
            Self::Copy => const { &[letter("c", Yes), with(Insert, Yes, Either)] },
            Self::NextTab => const { &[ctrl(Key::Named(Tab), Held::No)] },
            Self::PreviousTab => const { &[ctrl(Key::Named(Tab), Yes)] },
            Self::Settings => const { &[letter(",", Either)] },
            // `=` too: on a Latin American keyboard it needs `Shift`, and `+`
            // has a key of its own.
            Self::ZoomIn => const { &[letter("+", Either), letter("=", Either)] },
            Self::ZoomOut => const { &[letter("-", Either)] },
            Self::ZoomReset => const { &[letter("0", Either)] },
            Self::ToggleEditor => const { &[letter("e", Yes)] },
            Self::Search => const { &[letter("f", Yes)] },
            Self::NewTab => const { &[letter("t", Yes)] },
            Self::CloseTab => const { &[letter("w", Yes)] },
        }
    }

    /// The command that `key` asks for with those modifiers held, if any.
    pub fn of(key: Key<'_>, ctrl: bool, shift: bool, alt: bool) -> Option<Self> {
        let takes = |chord: &Chord| {
            let same = match (chord.key, key) {
                (Key::Named(one), Key::Named(other)) => one == other,
                (Key::Character(one), Key::Character(other)) => one.eq_ignore_ascii_case(other),
                _ => false,
            };
            same && chord.ctrl.takes(ctrl) && chord.shift.takes(shift) && chord.alt.takes(alt)
        };
        Self::ALL
            .into_iter()
            .find(|command| command.chords().iter().any(takes))
    }

    /// Its keys as they are shown, such as `Ctrl+Mayús+T`.
    pub fn shortcut(self, language: Language) -> String {
        let Some(chord) = self.chords().first() else {
            return String::new();
        };
        let mut said = String::new();
        if chord.ctrl == Held::Yes {
            said.push_str("Ctrl+");
        }
        if chord.shift == Held::Yes {
            said.push_str(text(language, Text::KeyShift));
            said.push('+');
        }
        match chord.key {
            Key::Character(character) => said.push_str(&character.to_uppercase()),
            Key::Named(NamedKey::PageUp) => said.push_str(text(language, Text::KeyPageUp)),
            Key::Named(NamedKey::PageDown) => said.push_str(text(language, Text::KeyPageDown)),
            Key::Named(named) => said.push_str(&format!("{named:?}")),
        }
        said
    }

    /// Whether it would do something now.
    pub fn available(self, state: State) -> bool {
        match self {
            Self::NextTab | Self::PreviousTab => state.tabs > 1,
            Self::Copy => state.selection,
            Self::ToggleEditor => state.integrated,
            _ => true,
        }
    }
}

#[cfg(test)]
mod tests;
