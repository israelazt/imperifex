//! The search box (T3.6): over the output, at its top right. What is looked
//! for, which match is seen of how many, and the buttons that go to another and
//! close it. It floats over the grid.

use imperifex_domain::draw::{DrawList, Icon, Rect, UiFont};
use imperifex_domain::i18n::{fill, text, Text};
use imperifex_domain::ports::TextMeasure;
use imperifex_domain::space::Space;
use imperifex_domain::view::{Action, Model, Point, Pointer, SearchView};

use crate::metrics;
use crate::text::{half_of_the_rest, Ink};

/// Where the box and its buttons are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Places {
    pub all: Rect,
    pub older: Rect,
    pub newer: Rect,
    pub close: Rect,
}

fn signed(pixels: u32) -> i32 {
    i32::try_from(pixels).unwrap_or(i32::MAX)
}

fn contains(area: Rect, (x, y): Point) -> bool {
    let inside = |at: i32, start: i32, size: u32| {
        (0..i64::from(size)).contains(&(i64::from(at) - i64::from(start)))
    };
    inside(x, area.x, area.width) && inside(y, area.y, area.height)
}

/// The box at the top right of `area`.
pub fn places(area: Rect, scale: f32) -> Places {
    let margin = Space::S.px(scale);
    let width =
        metrics::px(metrics::SEARCH_WIDTH, scale).min(area.width.saturating_sub(margin * 2));
    let tall = metrics::px(metrics::SEARCH_HEIGHT, scale);
    let all = Rect {
        x: area.x + signed(area.width.saturating_sub(width + margin)),
        y: area.y + signed(margin),
        width,
        height: tall,
    };
    let side = metrics::px(metrics::MORE_WIDTH, scale);
    let button = |from_the_right: u32| Rect {
        x: all.x + signed(width.saturating_sub(side * from_the_right + margin / 2)),
        width: side,
        ..all
    };
    Places {
        all,
        older: button(3),
        newer: button(2),
        close: button(1),
    }
}

/// What a press on the box asks. One anywhere on it stays there: nothing under
/// it is to be selected.
pub fn input(area: Rect, scale: f32, pointer: &Pointer) -> Option<Action> {
    let at = pointer.position.filter(|_| pointer.pressed)?;
    let found = places(area, scale);
    if !contains(found.all, at) {
        return None;
    }
    Some(if contains(found.older, at) {
        Action::SearchOlder
    } else if contains(found.newer, at) {
        Action::SearchNewer
    } else if contains(found.close, at) {
        Action::CloseSearch
    } else {
        Action::SearchBox
    })
}

/// How many matches there are and which one is seen.
fn said(model: &Model, view: &SearchView) -> String {
    match view.found {
        Some((at, count)) => fill(model.language, Text::SearchCount, &[&at, &count]),
        None if view.query.is_empty() => String::new(),
        None => text(model.language, Text::SearchNone).into(),
    }
}

pub fn draw(
    model: &Model,
    view: &SearchView,
    area: Rect,
    pointer: &Pointer,
    measure: &dyn TextMeasure,
    into: &mut DrawList,
) {
    let found = places(area, model.scale);
    let palette = model.palette;
    let border = metrics::px(metrics::BORDER, model.scale).max(1);
    let inside = Rect {
        x: found.all.x + signed(border),
        y: found.all.y + signed(border),
        width: found.all.width.saturating_sub(border * 2),
        height: found.all.height.saturating_sub(border * 2),
    };
    into.floating_rects.push((found.all, palette.accent));
    into.floating_rects.push((inside, palette.raised));
    // The texts are placed as any other, and then lifted over the grid.
    let mut over = DrawList::default();
    written(model, view, found, measure, &mut over, into);
    let ink = |font, logical, color| Ink {
        font,
        size: metrics::px(logical, model.scale),
        color,
    };
    let buttons = [
        (found.older, Icon::Up),
        (found.newer, Icon::More),
        (found.close, Icon::Close),
    ];
    for (area, icon) in buttons {
        if pointer.position.is_some_and(|at| contains(area, at)) {
            into.floating_rects.push((area, palette.line));
        }
        let glyph = ink(UiFont::Icons, metrics::BUTTON_ICON, palette.text);
        glyph.centred(icon, area, measure, &mut over);
    }
    into.floating_texts.append(&mut over.texts);
}

/// What is looked for, or the hint, with the cursor after it, and against the
/// buttons which match is seen. Texts go in `over` and the cursor, which
/// floats, in `into`.
fn written(
    model: &Model,
    view: &SearchView,
    found: Places,
    measure: &dyn TextMeasure,
    over: &mut DrawList,
    into: &mut DrawList,
) {
    let palette = model.palette;
    let ink = |logical, color| Ink {
        font: UiFont::Text,
        size: metrics::px(logical, model.scale),
        color,
    };
    let padding = signed(Space::M.px(model.scale));
    let words = ink(metrics::TEXT, palette.text);
    let dim = ink(metrics::SECONDARY_TEXT, palette.muted);
    let count = said(model, view);
    let count_wide = measure.width(&count, dim.font, dim.size);
    let count_x = found.older.x - signed(count_wide) - signed(Space::S.px(model.scale));
    dim.beside(count_x, found.all, count, measure, over);
    let x = found.all.x + padding;
    let room = u32::try_from(count_x - x - padding).unwrap_or(0);
    // The end of what is looked for is what is being written: it is kept.
    let shown = tail(&view.query, room, words, measure);
    let wide = if view.query.is_empty() {
        let hint = text(model.language, Text::SearchHint).to_string();
        dim.beside(x, found.all, hint, measure, over);
        0
    } else {
        words.beside(x, found.all, shown, measure, over)
    };
    let line = measure.line_height(words.font, words.size);
    let cursor = Rect {
        x: x + signed(wide),
        y: found.all.y + half_of_the_rest(found.all.height, line),
        width: metrics::px(metrics::CURSOR_WIDTH, model.scale).max(1),
        height: line,
    };
    into.floating_rects.push((cursor, palette.accent));
}

/// As much of the end of `text` as fits in `room`.
fn tail(text: &str, room: u32, letters: Ink, measure: &dyn TextMeasure) -> String {
    let fits = |part: &str| measure.width(part, letters.font, letters.size) <= room;
    let start = text
        .char_indices()
        .map(|(at, _)| at)
        .find(|&at| fits(&text[at..]));
    start.map(|at| text[at..].to_string()).unwrap_or_default()
}

#[cfg(test)]
mod tests;
