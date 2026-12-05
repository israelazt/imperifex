//! The frame under the high contrast of Windows (P6): it is painted with the
//! colours the system gives. The grid keeps the 16 of a theme, with the minimum
//! contrast always on.

use super::contrast::contrast;
use super::{palette, Palette, Rgb, Theme};

/// The colours Windows says to use while its high contrast is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemColors {
    pub window: Rgb,
    pub window_text: Rgb,
    pub highlight: Rgb,
    pub highlight_text: Rgb,
    pub gray_text: Rgb,
    pub link: Rgb,
}

/// The palette of the frame with the system's colours. Nothing is told apart by
/// a shade of the window's: every surface is the window.
pub fn contrast_palette(system: SystemColors) -> Palette {
    let SystemColors {
        window,
        window_text,
        highlight,
        highlight_text,
        gray_text,
        link,
    } = system;
    let dark = contrast(window, Rgb::WHITE) >= contrast(window, Rgb::BLACK);
    let theme = if dark { Theme::Dark } else { Theme::Light };
    Palette {
        background: window,
        canvas: window,
        panel: window,
        card: window,
        selected_block: window,
        text: window_text,
        text_secondary: window_text,
        accent: highlight,
        accent_text: link,
        on_accent: highlight_text,
        error_text: window_text,
        dim: gray_text,
        fail_mark: window_text,
        fail_chip: window_text,
        on_fail_chip: window,
        close_hover: highlight,
        on_close_hover: highlight_text,
        text_selection: highlight,
        ansi: palette(theme).ansi,
        raised: window,
        muted: window_text,
        line: window,
        ok: window_text,
        warning: window_text,
        waiting: link,
        suggestion: gray_text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::selected_ink;

    /// As the black theme of Windows.
    const BLACK: SystemColors = SystemColors {
        window: Rgb::BLACK,
        window_text: Rgb::WHITE,
        highlight: Rgb(26, 235, 255),
        highlight_text: Rgb::BLACK,
        gray_text: Rgb(63, 242, 63),
        link: Rgb(255, 255, 0),
    };

    #[test]
    fn the_frame_takes_the_systems_colours_and_the_grid_keeps_a_themes() {
        let found = contrast_palette(BLACK);
        assert_eq!((found.canvas, found.text), (Rgb::BLACK, Rgb::WHITE));
        assert_eq!(
            (found.accent, found.on_accent),
            (BLACK.highlight, Rgb::BLACK)
        );
        assert_eq!(found.ansi, palette(Theme::Dark).ansi);
        let white = SystemColors {
            window: Rgb::WHITE,
            window_text: Rgb::BLACK,
            ..BLACK
        };
        assert_eq!(contrast_palette(white).ansi, palette(Theme::Light).ansi);
    }

    #[test]
    fn selected_text_is_read_on_the_systems_highlight() {
        let found = contrast_palette(BLACK);
        let ink = selected_ink(Rgb::WHITE, &found);
        assert!(contrast(ink, found.text_selection) >= 4.5, "{ink:?}");
    }
}
