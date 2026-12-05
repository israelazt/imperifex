//! The name of a tab, or the field where it is being written (T8.2).

use imperifex_domain::draw::{shortened, tail, DrawList, Rect};
use imperifex_domain::ports::TextMeasure;
use imperifex_domain::theme::Rgb;
use imperifex_domain::view::{Model, RenamingView};

use super::signed;
use crate::metrics;
use crate::parts::piece;
use crate::text::{half_of_the_rest, Ink};

/// Writes `name` at `x`, in what the tab at `area` has `room` for: cut at its
/// end if it does not fit.
pub fn draw(
    name: &str,
    letters: Ink,
    (x, area, room): (i32, Rect, u32),
    measure: &dyn TextMeasure,
    into: &mut DrawList,
) {
    let said = shortened(name, &|text| {
        measure.width(text, letters.font, letters.size) <= room
    });
    if !said.is_empty() {
        letters.beside(x, area, said, measure, into);
    }
}

/// The field in the place of the name, in the `letters` of the tab and over what
/// is `behind` them: a selected name is written the other way round, and else
/// the cursor goes after it. Its end is what is being written: it is what is
/// kept in sight.
pub fn draw_field(
    model: &Model,
    open: &RenamingView,
    (letters, behind): (Ink, Rgb),
    (x, area, room): (i32, Rect, u32),
    measure: &dyn TextMeasure,
    into: &mut DrawList,
) {
    let cursor = metrics::px(metrics::CURSOR_WIDTH, model.scale).max(1);
    // A tab as narrow as its padding has nowhere to show it.
    if room == 0 {
        return;
    }
    // A tab is as wide as its name: the cursor goes in the padding after it.
    let shown = tail(&open.text, &|text| {
        measure.width(text, letters.font, letters.size) <= room
    });
    let wide = measure.width(&shown, letters.font, letters.size);
    let line = measure.line_height(letters.font, letters.size);
    let top = area.y + half_of_the_rest(area.height, line);
    let (from, width) = if open.selected {
        (x, wide)
    } else {
        (x + signed(wide), cursor)
    };
    let mark = Rect {
        x: from,
        y: top,
        width,
        height: line,
    };
    piece(mark, letters.color, into);
    let written = Ink {
        color: if open.selected { behind } else { letters.color },
        ..letters
    };
    if !shown.is_empty() {
        written.beside(x, area, shown, measure, into);
    }
}
