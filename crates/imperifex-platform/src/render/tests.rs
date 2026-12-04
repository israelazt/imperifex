//! A frame drawn on a texture and read back: the shaders, the atlas and the
//! blending, with no window. It needs a graphics card.

use std::rc::Rc;

use imperifex_domain::draw::{DrawList, Rect, Rounded, TextRun, UiFont};
use imperifex_domain::theme::Rgb;

use super::offscreen;
use super::painter::Painter;
use crate::text::DirectWriteText;

const SIZE: (u32, u32) = (64, 32);

/// The colours of the pixels of `list` drawn, row by row.
fn pixels(painter: &mut Painter, list: &DrawList) -> Vec<Rgb> {
    let bytes = offscreen::pixels(painter, list, None, SIZE).expect("the pixels");
    let pixels = bytes.as_chunks::<4>().0.iter();
    pixels.map(|p| Rgb(p[0], p[1], p[2])).collect()
}

#[test]
fn rectangles_and_letters_reach_the_pixels_in_their_colours() {
    // A hosted runner has no graphics card: skipped there on purpose.
    if std::env::var_os("IMPERIFEX_NO_HARDWARE").is_some() {
        return;
    }
    let text = Rc::new(DirectWriteText::new("Consolas").expect("DirectWrite"));
    let mut painter = Painter::new(text).expect("a graphics card");
    let rect = |x, width| Rect {
        x,
        y: 0,
        width,
        height: 32,
    };
    let (red, blue) = (Rgb(200, 10, 20), Rgb(10, 20, 200));
    let list = DrawList {
        rects: vec![(rect(0, 64), red), (rect(32, 32), blue)],
        texts: vec![TextRun {
            x: 4,
            y: 2,
            text: "H".into(),
            color: Rgb::WHITE,
            font: UiFont::Text,
            size: 24,
        }],
        ..DrawList::default()
    };
    let found = pixels(&mut painter, &list);
    let at = |x: usize, y: usize| found[y * SIZE.0 as usize + x];
    assert_eq!((at(1, 1), at(63, 31), at(31, 31)), (red, blue, red));
    let left = || (0..32).flat_map(|y| (4..32).map(move |x| (x, y)));
    let white = left().filter(|&(x, y)| at(x, y) == Rgb::WHITE).count();
    assert!(white > 20, "{white} white pixels");
    // Smoothed edges: between the letter's colour and what is under it.
    let between = left().filter(|&(x, y)| ![red, Rgb::WHITE].contains(&at(x, y)));
    assert!(between.count() > 0);
    // Nothing of the letter went past it.
    assert!((32..64).all(|x| (0..32).all(|y| at(x, y) == blue)));
    // The second time the glyph comes from the atlas, and it looks the same.
    assert_eq!(pixels(&mut painter, &list), found);
    painter.forget_glyphs();
    assert_eq!(pixels(&mut painter, &list), found);
}

#[test]
fn rounded_corners_leave_what_is_under_them_and_are_smoothed() {
    if std::env::var_os("IMPERIFEX_NO_HARDWARE").is_some() {
        return;
    }
    let text = Rc::new(DirectWriteText::new("Consolas").expect("DirectWrite"));
    let mut painter = Painter::new(text).expect("a graphics card");
    let whole = Rect {
        x: 0,
        y: 0,
        width: 64,
        height: 32,
    };
    let (under, over) = (Rgb(10, 20, 200), Rgb(200, 10, 20));
    let list = DrawList {
        rects: vec![(whole, under)],
        rounded: vec![Rounded {
            area: whole,
            radius: 8,
            color: over,
        }],
        ..DrawList::default()
    };
    let found = pixels(&mut painter, &list);
    let at = |x: usize, y: usize| found[y * SIZE.0 as usize + x];
    for corner in [(0, 0), (63, 0), (0, 31), (63, 31)] {
        assert_eq!(at(corner.0, corner.1), under, "{corner:?}");
    }
    // The middle and the middle of each side are the colour, to their edge.
    for inside in [(32, 16), (32, 0), (32, 31), (0, 16), (63, 16)] {
        assert_eq!(at(inside.0, inside.1), over, "{inside:?}");
    }
    let between = (0..8)
        .flat_map(|y| (0..8).map(move |x| (x, y)))
        .filter(|&(x, y)| ![under, over].contains(&at(x, y)));
    assert!(between.count() > 0);
}
