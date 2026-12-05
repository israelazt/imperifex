//! Against the fonts installed in Windows, only with those that every Windows
//! has. No window and no graphics card.

use imperifex_domain::draw::{Icon, Weight};

use super::*;

fn text_with(family: &str) -> DirectWriteText {
    DirectWriteText::new(family).expect("DirectWrite and the fonts of Windows")
}

fn letter(text: &DirectWriteText, character: char) -> Picture {
    let shaped = text.shape(UiFont::TEXT, character, 32).expect("a glyph");
    text.picture(shaped.key).expect("its picture")
}

#[test]
fn the_fonts_the_program_carries_are_found_without_being_installed() {
    let text = text_with("Iosevka Charon Mono");
    assert!(text.found_grid_font());
    let own = text.own.as_ref().expect("the program's fonts");
    for name in [embedded::WORDS, "Iosevka Charon Mono", embedded::ICONS] {
        assert!(
            face::family(&own.collection, name).unwrap().is_some(),
            "{name}"
        );
    }
    // The weights are four faces that draw differently.
    let heavy = Weight::ALL.map(|weight| {
        let shaped = text.shape(UiFont::Ui(weight), 'H', 48).expect("a glyph");
        assert_eq!(shaped.key.face, number_of(UiFont::Ui(weight)));
        text.picture(shaped.key)
            .expect("its picture")
            .coverage
            .iter()
            .map(|&c| u64::from(c))
            .sum::<u64>()
    });
    assert!(heavy.windows(2).all(|two| two[0] < two[1]), "{heavy:?}");
    // And the grid's bold is Iosevka's.
    let ink = |bold| {
        let shaped = text.shape(UiFont::Mono { bold }, 'H', 48).expect("a glyph");
        text.picture(shaped.key).expect("its picture").coverage
    };
    assert_ne!(ink(false), ink(true));
}

#[test]
fn every_figure_of_the_words_is_as_wide_as_the_widest() {
    let text = text_with("Consolas");
    for weight in Weight::ALL {
        let width = |words| text.width(words, UiFont::Ui(weight), 40);
        assert_eq!(width("1111111111"), width("0000000000"), "{weight:?}");
        // Letters keep their own widths.
        assert!(width("iiiiiiiiii") < width("WWWWWWWWWW"));
    }
}

#[test]
fn the_grids_font_keeps_what_a_terminal_draws() {
    let text = text_with("Iosevka Charon Mono");
    for character in "aÑ€λЖ→≤⌘─│┼╭▀▄█▓■✓✗⠿\u{E0B0}".chars() {
        let shaped = text.shape(UiFont::MONO, character, 20).expect("a glyph");
        assert_eq!(shaped.key.face, GRID_FACES, "{character:?}");
        assert_ne!(shaped.key.glyph, 0, "{character:?}");
    }
}

#[test]
fn a_font_that_is_not_installed_gives_the_spare_one() {
    let consolas = text_with("Consolas");
    assert!(consolas.found_grid_font());
    let spare = text_with("No Such Font 8d2f");
    assert!(!spare.found_grid_font());
    assert_eq!(spare.cell(12.0, 1.0, 1.5), consolas.cell(12.0, 1.0, 1.5));
}

#[test]
fn the_cell_of_consolas_grows_with_the_scale() {
    let text = text_with("Consolas");
    let at = |scale| text.cell(12.0, scale, 1.5).expect("a cell");
    let (one, half_more) = (at(1.0), at(1.5));
    assert!(one.width > 5 && one.width < one.height, "{one:?}");
    assert!(one.baseline > 0 && one.baseline < one.height, "{one:?}");
    assert!(half_more.width > one.width && half_more.height > one.height);
}

#[test]
fn a_letter_has_a_picture_above_the_baseline_and_a_space_has_none() {
    let text = text_with("Consolas");
    let a = letter(&text, 'A');
    assert!(a.width > 5 && a.height > 10, "{} {}", a.width, a.height);
    assert_eq!(a.coverage.len(), (a.width * a.height) as usize);
    assert!(a.top < 0 && a.top + a.height as i32 <= 1, "{}", a.top);
    // Solid inside and smoothed at its edges.
    assert!(a.coverage.iter().any(|&c| c > 250));
    assert!(a.coverage.iter().any(|&c| c > 0 && c < 250));
    assert_eq!(letter(&text, ' '), Picture::default());
}

#[test]
fn words_measure_the_sum_of_their_letters_and_grow_with_the_scale() {
    let text = text_with("Consolas");
    let width = |words, size| text.width(words, UiFont::TEXT, size);
    assert_eq!(width("", 13), 0);
    assert!(width("W", 13) > width("i", 13));
    assert!(width("Minimizar", 13) > width("Cerrar", 13));
    assert!(width("Cerrar", 26) > width("Cerrar", 13));
    let line = text.line_height(UiFont::TEXT, 12);
    assert!((12..=24).contains(&line), "{line}");
    let ascent = text.ascent(UiFont::TEXT, 12);
    assert!(ascent > 0 && ascent < line as i32, "{ascent}");
}

#[test]
fn every_icon_is_in_the_icon_font_but_those_we_draw() {
    let text = text_with("Consolas");
    for icon in Icon::ALL.into_iter().filter(|icon| !icon.is_drawn()) {
        let shaped = text
            .shape(UiFont::Icons, icon.character(), 10)
            .expect("a glyph");
        assert_eq!(shaped.key.face, ICONS_FACE);
        assert_ne!(shaped.key.glyph, 0, "{icon:?}");
        let picture = text.picture(shaped.key).expect("its picture");
        assert!(picture.width > 0, "{icon:?}");
    }
}

#[test]
fn the_icon_of_a_shell_is_drawn_to_fill_the_line_of_the_icons() {
    let text = text_with("Consolas");
    let shaped = text
        .shape(UiFont::Icons, Icon::Shell.character(), 20)
        .expect("a glyph");
    let picture = text.picture(shaped.key).expect("its picture");
    assert_eq!((picture.width, picture.height), (20, 20));
    assert_eq!(picture.coverage.len(), 400);
    assert_eq!(
        text.width(&Icon::Shell.character().to_string(), UiFont::Icons, 20),
        20
    );
    // As the glyphs of the icon font, it ends on the baseline.
    assert_eq!(text.line_height(UiFont::Icons, 20), 20);
    assert_eq!(picture.top, -20);
}

#[test]
fn the_logo_is_drawn_at_the_size_of_each_scale_and_is_not_the_shells_icon() {
    let text = text_with("Consolas");
    for side in [24, 36] {
        let of = |icon: Icon| {
            let shaped = text
                .shape(UiFont::Icons, icon.character(), side)
                .expect("a glyph");
            (shaped.key, text.picture(shaped.key).expect("its picture"))
        };
        let (logo_key, logo) = of(Icon::Logo);
        let (shell_key, shell) = of(Icon::Shell);
        assert_ne!(logo_key, shell_key);
        assert_eq!((logo.width, logo.height), (side, side));
        assert_ne!(logo.coverage, shell.coverage);
        assert!(logo.coverage.contains(&255));
    }
}

#[test]
fn a_character_the_font_does_not_have_comes_from_another_one() {
    let text = text_with("Consolas");
    let shaped = text.shape(UiFont::TEXT, '漢', 32).expect("a glyph");
    assert!(shaped.key.face >= GRID_FACES + 4, "{shaped:?}");
    assert_ne!(shaped.key.glyph, 0);
    assert!(text.picture(shaped.key).expect("its picture").width > 10);
    // Another character of the same font is the same face, not one more.
    let again = text.shape(UiFont::TEXT, '字', 32).expect("a glyph");
    assert_eq!(again.key.face, shaped.key.face);
}

#[test]
fn bold_and_italic_are_faces_that_draw_differently() {
    let text = text_with("Consolas");
    let pictures: Vec<_> = (0..4)
        .map(|look| {
            let shaped = text
                .shape_in(GRID_FACES + look, 'a', 32.0)
                .expect("a glyph");
            text.picture(shaped.key).expect("its picture")
        })
        .collect();
    for (at, picture) in pictures.iter().enumerate() {
        assert!(!pictures[at + 1..].contains(picture), "{at}");
    }
}
