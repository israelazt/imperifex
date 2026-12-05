//! Fakes of the ports, for the tests of this crate.

use imperifex_domain::draw::UiFont;
use imperifex_domain::i18n::Language;
use imperifex_domain::ports::TextMeasure;
use imperifex_domain::theme::{palette, Theme};
use imperifex_domain::view::Model;

/// Every character is as wide as the size of the letters, and a line is 4 more
/// than it.
pub struct FixedWidth;

impl TextMeasure for FixedWidth {
    fn width(&self, text: &str, _font: UiFont, size: u32) -> u32 {
        let characters = u32::try_from(text.chars().count()).unwrap_or(u32::MAX);
        characters.saturating_mul(size)
    }

    fn line_height(&self, _font: UiFont, size: u32) -> u32 {
        size + 4
    }
}

/// A window with nothing in it, dark, at 100 %.
pub fn model() -> Model {
    Model {
        title: String::new(),
        tab_profiles: Vec::new(),
        tabs: Vec::new(),
        active_tab: 0,
        renaming: None,
        menu: None,
        focus: Default::default(),
        settings: None,
        search: None,
        on_link: false,
        language: Language::Spanish,
        palette: palette(Theme::Dark),
        scale: 1.0,
        window: (800, 600),
        maximized: false,
        focused: true,
        full_screen: false,
        reduced_motion: false,
        high_contrast: false,
        notice: Vec::new(),
        editor: None,
        toast: None,
        blocks: Vec::new(),
    }
}
