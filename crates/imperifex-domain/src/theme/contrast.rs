//! How well two colours are told apart, as WCAG 2 measures it.

use super::Rgb;

/// The relative luminance, from 0 (black) to 1 (white).
pub fn luminance(colour: Rgb) -> f32 {
    let linear = |channel: u8| {
        let value = f32::from(channel) / 255.0;
        if value <= 0.040_45 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(colour.0) + 0.7152 * linear(colour.1) + 0.0722 * linear(colour.2)
}

/// From 1 (the same) to 21 (black on white). The order does not matter.
pub fn contrast(a: Rgb, b: Rgb) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{palette, Palette, Theme};

    /// The lowest contrast of `colour` over `backgrounds`.
    fn worst(colour: Rgb, backgrounds: &[Rgb]) -> f32 {
        backgrounds
            .iter()
            .map(|&background| contrast(colour, background))
            .fold(f32::MAX, f32::min)
    }

    /// Everything the frame writes on.
    fn frame(p: &Palette) -> [Rgb; 5] {
        [p.background, p.canvas, p.panel, p.card, p.selected_block]
    }

    /// Where a program's text may end up.
    fn behind_cells(p: &Palette) -> [Rgb; 3] {
        [p.canvas, p.selected_block, p.panel]
    }

    #[test]
    fn black_on_white_is_21_and_a_colour_on_itself_is_1() {
        assert!((contrast(Rgb::BLACK, Rgb::WHITE) - 21.0).abs() < 0.001);
        assert!((contrast(Rgb::WHITE, Rgb::BLACK) - 21.0).abs() < 0.001);
        assert!((contrast(Rgb(90, 20, 200), Rgb(90, 20, 200)) - 1.0).abs() < 0.001);
    }

    #[test]
    fn every_text_colour_reads_on_every_background_of_its_theme() {
        // The least measured with the guide's values (2026-12-03).
        for (theme, at_least) in [(Theme::Dark, 6.16), (Theme::Light, 4.86)] {
            let p = palette(theme);
            for colour in [p.text, p.text_secondary, p.accent_text, p.error_text] {
                let found = worst(colour, &frame(p));
                assert!(found >= at_least, "{theme:?} {colour:?} {found}");
            }
        }
    }

    #[test]
    fn what_goes_on_a_fill_reads_and_the_mark_of_a_tab_is_made_out() {
        for theme in Theme::ALL {
            let p = palette(theme);
            let on_mint = contrast(p.on_accent, p.accent);
            assert!(on_mint >= 10.0, "{theme:?}: {on_mint}");
            let on_red = contrast(p.on_fail_chip, p.fail_chip);
            assert!(on_red >= 5.3, "{theme:?}: {on_red}");
            // A shape, not text.
            let mark = worst(p.dim, &frame(p));
            assert!(mark >= 3.9, "{theme:?}: {mark}");
        }
    }

    #[test]
    fn the_ansi_ones_read_and_the_grey_one_can_be_made_out() {
        for theme in Theme::ALL {
            let p = palette(theme);
            // 0 is "black", used above all as a background.
            for index in (1..=7).chain(9..=15) {
                let found = worst(p.ansi[index], &behind_cells(p));
                assert!(found >= 4.5, "{theme:?} ansi {index}: {found}");
            }
            let grey = worst(p.ansi[8], &behind_cells(p));
            assert!(grey >= 4.0, "{theme:?} ansi 8: {grey}");
            assert_eq!(p.ansi[1], p.error_text, "{theme:?}");
        }
    }

    #[test]
    fn selected_text_reads_and_the_selection_is_seen() {
        for theme in Theme::ALL {
            let p = palette(theme);
            let text = contrast(p.text, p.text_selection);
            assert!(text >= 4.5, "{theme:?}: {text}");
            let seen = contrast(p.text_selection, p.canvas);
            assert!(seen >= 1.3, "{theme:?}: {seen}");
        }
    }

    #[test]
    fn the_icon_that_closes_reads_on_its_red() {
        for theme in Theme::ALL {
            let p = palette(theme);
            let found = contrast(p.on_close_hover, p.close_hover);
            assert!(found >= 4.5, "{theme:?}: {found}");
        }
    }
}
