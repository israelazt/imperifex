//! The name of a tab, or the field where it is being written (T8.2).

use imperifex_domain::draw::{shortened, tail, DrawList, Rect, Rounded, UiFont};
use imperifex_domain::ports::TextMeasure;
use imperifex_domain::view::{Model, RenamingView};

use super::signed;
use crate::metrics;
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

/// The field in the place of the name: behind a selected name the colour of a
/// selection, and else the cursor after it. Its end is what is being written:
/// it is what is kept in sight.
pub fn draw_field(
    model: &Model,
    open: &RenamingView,
    (x, area, room): (i32, Rect, u32),
    measure: &dyn TextMeasure,
    into: &mut DrawList,
) {
    let letters = Ink {
        font: UiFont::TEXT,
        size: metrics::px(metrics::TAB_TEXT, model.scale),
        color: model.palette.text,
    };
    let cursor = metrics::px(metrics::CURSOR_WIDTH, model.scale).max(1);
    // A tab as narrow as its icon has nowhere to show it.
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
    let (from, width, color) = if open.selected {
        (x, wide, model.palette.text_selection)
    } else {
        (x + signed(wide), cursor, model.palette.accent)
    };
    // In the layer of the tab's own background, which would hide it otherwise.
    into.rounded.push(Rounded {
        area: Rect {
            x: from,
            y: top,
            width,
            height: line,
        },
        radius: 0,
        color,
    });
    if !shown.is_empty() {
        letters.beside(x, area, shown, measure, into);
    }
}
