//! What the interface asks to have drawn, in physical pixels from the top left
//! of the window.

use crate::theme::Rgb;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// The weights of the interface's letters that the program carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weight {
    Medium,
    SemiBold,
    Bold,
    ExtraBold,
}

impl Weight {
    pub const ALL: [Self; 4] = [Self::Medium, Self::SemiBold, Self::Bold, Self::ExtraBold];
}

/// The fonts of the interface; the grid has the one chosen in the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UiFont {
    /// The words, in Saira Condensed. All its figures are as wide as the
    /// widest, so that numbers that change do not move.
    Ui(Weight),
    Icons,
    /// That of the output, for what is written as in it.
    Mono {
        bold: bool,
    },
}

impl UiFont {
    /// That of the interface's words.
    pub const TEXT: Self = Self::Ui(Weight::SemiBold);
    /// That of what is written as in the output.
    pub const MONO: Self = Self::Mono { bold: false };
}

/// The icons of the interface, as characters of its icon font, Lucide. The one of a
/// shell and the logo are not in it: they are drawn by [`crate::prompt_icon`]
/// and [`crate::logo`], and their characters only name them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Minimize,
    Maximize,
    Restore,
    Close,
    /// A tab with a shell.
    Shell,
    /// A command that went well, and one that did not.
    Check,
    Cross,
    Copy,
    /// A new tab, and the menu of those that can be opened.
    Add,
    More,
    /// Upwards.
    Up,
    /// The choice before, and the next one.
    Back,
    Forward,
    Logo,
}

impl Icon {
    pub const ALL: [Self; 14] = [
        Self::Minimize,
        Self::Maximize,
        Self::Restore,
        Self::Close,
        Self::Shell,
        Self::Check,
        Self::Cross,
        Self::Copy,
        Self::Add,
        Self::More,
        Self::Up,
        Self::Back,
        Self::Forward,
        Self::Logo,
    ];

    /// Whether the program draws it itself.
    pub fn is_drawn(self) -> bool {
        matches!(self, Self::Shell | Self::Logo)
    }

    /// Its code point in Lucide; of those drawn, only a name.
    pub fn character(self) -> char {
        match self {
            Self::Minimize => '\u{e11c}',
            Self::Maximize => '\u{e167}',
            Self::Restore => '\u{e4a2}',
            Self::Close => '\u{e1b2}',
            Self::Shell => '\u{F8FF}',
            Self::Check => '\u{e06c}',
            Self::Cross => '\u{e084}',
            Self::Copy => '\u{e09e}',
            Self::Add => '\u{e13d}',
            Self::More => '\u{e06d}',
            Self::Up => '\u{e070}',
            Self::Back => '\u{e06e}',
            Self::Forward => '\u{e06f}',
            Self::Logo => '\u{F8FE}',
        }
    }
}

/// As much of `text` as `fits`, ending in `…` if it was cut; nothing if not
/// even that does.
pub fn shortened(text: &str, fits: &dyn Fn(&str) -> bool) -> String {
    if fits(text) {
        return text.into();
    }
    text.char_indices()
        .rev()
        .map(|(end, _)| format!("{}…", text[..end].trim_end()))
        .find(|cut| fits(cut))
        .unwrap_or_default()
}

/// As much of the end of `text` as `fits`.
pub fn tail(text: &str, fits: &dyn Fn(&str) -> bool) -> String {
    let start = text
        .char_indices()
        .map(|(at, _)| at)
        .find(|&at| fits(&text[at..]));
    start.map(|at| text[at..].to_string()).unwrap_or_default()
}

/// One line of text, from its top left corner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextRun {
    pub x: i32,
    pub y: i32,
    pub text: String,
    pub color: Rgb,
    pub font: UiFont,
    /// The size of its letters in physical pixels.
    pub size: u32,
}

/// A rectangle with its corners rounded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rounded {
    pub area: Rect,
    /// In physical pixels.
    pub radius: u32,
    pub color: Rgb,
}

/// Rectangles first, in order, then the rounded ones, and the texts over them. What floats is drawn
/// last, the same way, over those and over the grid of the terminal, which goes
/// between the rectangles and the texts.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DrawList {
    pub rects: Vec<(Rect, Rgb)>,
    pub rounded: Vec<Rounded>,
    pub texts: Vec<TextRun>,
    pub floating_rects: Vec<(Rect, Rgb)>,
    pub floating_texts: Vec<TextRun>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_text_is_cut_to_what_fits_with_an_ellipsis() {
        let in_five = |text: &str| text.chars().count() <= 5;
        assert_eq!(shortened("corto", &in_five), "corto");
        assert_eq!(shortened("ñandú grande", &in_five), "ñand…");
        // No space is left before the ellipsis.
        assert_eq!(shortened("uno dos", &in_five), "uno…");
        assert_eq!(shortened("largo texto", &|_| false), "");
    }
}
