//! The colours of each theme. The only place where a colour is written.

use super::Theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub const BLACK: Self = Self(0, 0, 0);
    pub const WHITE: Self = Self(255, 255, 255);

    /// From `0xRRGGBB`, as colours are usually written.
    const fn hex(value: u32) -> Self {
        let [_, r, g, b] = value.to_be_bytes();
        Self(r, g, b)
    }
}

/// What each colour is for, in the Arena style. A state is never said with its
/// colour alone.
#[derive(Debug, PartialEq, Eq)]
pub struct Palette {
    /// Behind the header.
    pub background: Rgb,
    /// The output, and the grid's default background.
    pub canvas: Rgb,
    /// The pieces of the header, the editor and the agents' panel.
    pub panel: Rgb,
    /// Cards inside the agents' panel.
    pub card: Rgb,
    /// Behind the chosen block.
    pub selected_block: Rgb,
    pub text: Rgb,
    pub text_secondary: Rgb,
    /// The mint as a fill: the active tab, chips, the main button, the cursor.
    /// Never text: on the light theme it would not be read.
    pub accent: Rgb,
    /// The mint as text: the path and the prompt.
    pub accent_text: Rgb,
    /// Text and icons on `accent`.
    pub on_accent: Rgb,
    /// Lines of error.
    pub error_text: Rgb,
    /// The mark of a tab whose agent works: a shape, never text.
    pub dim: Rgb,
    /// The mark of a block that failed.
    pub fail_mark: Rgb,
    /// The chip that says a block failed, and its text.
    pub fail_chip: Rgb,
    pub on_fail_chip: Rgb,
    /// Under the button that closes while the mouse is on it, as in Windows,
    /// and the colour of its icon then.
    pub close_hover: Rgb,
    pub on_close_hover: Rgb,
    /// Behind the selected text: `accent` mixed into `canvas`.
    pub text_selection: Rgb,
    /// The 16 colours a program asks for by number.
    pub ansi: [Rgb; 16],
    // What the parts not yet redesigned still ask for. Each has the value of
    // the colour that replaces it, and they go in R8.2.
    pub raised: Rgb,
    pub muted: Rgb,
    pub line: Rgb,
    pub ok: Rgb,
    pub warning: Rgb,
    pub waiting: Rgb,
    pub suggestion: Rgb,
}

/// The colours a theme chooses; the rest follow from these.
#[derive(Clone, Copy)]
struct Chosen {
    background: u32,
    canvas: u32,
    panel: u32,
    card: u32,
    selected_block: u32,
    text: u32,
    text_secondary: u32,
    accent_text: u32,
    error_text: u32,
    dim: u32,
    /// 20 % of the mint on the dark theme and 55 % on the light one: the least
    /// that is seen (1.3) on `canvas` and, on the dark one, on `panel`.
    text_selection: u32,
    ansi: [u32; 16],
}

const fn arena(chosen: Chosen) -> Palette {
    let text = Rgb::hex(chosen.text);
    let text_secondary = Rgb::hex(chosen.text_secondary);
    let accent_text = Rgb::hex(chosen.accent_text);
    let background = Rgb::hex(chosen.background);
    let panel = Rgb::hex(chosen.panel);
    Palette {
        background,
        canvas: Rgb::hex(chosen.canvas),
        panel,
        card: Rgb::hex(chosen.card),
        selected_block: Rgb::hex(chosen.selected_block),
        text,
        text_secondary,
        accent: Rgb::hex(0x00E5A8),
        accent_text,
        on_accent: Rgb::hex(0x04231A),
        error_text: Rgb::hex(chosen.error_text),
        dim: Rgb::hex(chosen.dim),
        fail_mark: Rgb::hex(0xF0473C),
        fail_chip: Rgb::hex(0xC9302A),
        on_fail_chip: Rgb::WHITE,
        close_hover: Rgb::hex(0xC42B1C),
        on_close_hover: Rgb::WHITE,
        text_selection: Rgb::hex(chosen.text_selection),
        ansi: ansi(chosen.ansi),
        raised: panel,
        muted: text_secondary,
        line: background,
        ok: text_secondary,
        warning: text,
        waiting: accent_text,
        suggestion: text_secondary,
    }
}

/// Its red (1) is `error_text`, so that what a program writes in red reads as a
/// failure does (P5).
const DARK: Palette = arena(Chosen {
    background: 0x0A121A,
    canvas: 0x0A121A,
    panel: 0x142230,
    card: 0x1B2D3E,
    selected_block: 0x142230,
    text: 0xF2F8FB,
    text_secondary: 0xA3B4C0,
    accent_text: 0x00E5A8,
    error_text: 0xFF8A80,
    dim: 0x7C90A0,
    text_selection: 0x083C36,
    ansi: [
        0x5C5C5C, 0xFF8A80, 0xA5D66F, 0xF5C451, 0x7AA7FF, 0xE08BF0, 0x4CD7F6, 0xCACACA, 0x8C8C8C,
        0xFFA198, 0xC2E89A, 0xFFD97A, 0xA5C3FF, 0xEDB1F7, 0x8BE6FA, 0xF4F4F5,
    ],
});

/// Its "white" ones (7 and 15) are dark greys, so that what a program writes in
/// white is read on white (T-D20).
const LIGHT: Palette = arena(Chosen {
    background: 0xD5E0E6,
    canvas: 0xF2F6F8,
    panel: 0xFFFFFF,
    card: 0xEEF3F6,
    selected_block: 0xE1E9EE,
    text: 0x0D1A24,
    text_secondary: 0x465663,
    accent_text: 0x00583F,
    error_text: 0xB3261E,
    dim: 0x5C6E7B,
    text_selection: 0x6DEDCC,
    ansi: [
        0x18181B, 0xB3261E, 0x3D6B00, 0x7A5200, 0x1F4FBF, 0x8A2E9E, 0x006781, 0x55555E, 0x6B6B74,
        0xC0342A, 0x427500, 0x8A5D00, 0x2B5FD9, 0x9E3BB3, 0x00708C, 0x3F3F46,
    ],
});

const fn ansi(values: [u32; 16]) -> [Rgb; 16] {
    let mut colours = [Rgb::BLACK; 16];
    let mut at = 0;
    while at < values.len() {
        colours[at] = Rgb::hex(values[at]);
        at += 1;
    }
    colours
}

pub fn palette(theme: Theme) -> &'static Palette {
    match theme {
        Theme::Dark => &DARK,
        Theme::Light => &LIGHT,
    }
}
