//! The settings screen (T3.5), where the output goes: a title with the button
//! that closes it, a row for each setting with its value between two arrows,
//! and under them how the keys do the same.

use imperifex_domain::draw::{DrawList, Icon, Rect, Rounded, UiFont};
use imperifex_domain::i18n::{text, Text};
use imperifex_domain::ports::TextMeasure;
use imperifex_domain::space::Space;
use imperifex_domain::theme::Rgb;
use imperifex_domain::type_style::TextStyle;
use imperifex_domain::view::{Action, Model, Point, Pointer, SettingRow, SettingsView};

use crate::metrics;
use crate::text::{half_of_the_rest, Ink};

/// Where the screen's parts are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Places {
    pub title: Rect,
    pub close: Rect,
    pub rows: Vec<RowPlace>,
    /// Under the last row.
    pub under: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RowPlace {
    pub area: Rect,
    /// The arrows that go to the choice before and to the next one.
    pub back: Rect,
    pub value: Rect,
    pub forward: Rect,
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

/// The screen takes `area`, no wider than is comfortable to read, in the middle
/// of it. Rows that do not fit are drawn all the same, closer.
pub fn places(view: &SettingsView, area: Rect, scale: f32) -> Places {
    let px = |logical| metrics::px(logical, scale);
    let side = Space::L.px(scale);
    let width = area
        .width
        .saturating_sub(side * 2)
        .min(px(metrics::SETTINGS_WIDTH));
    let x = area.x + half_of_the_rest(area.width, width);
    let tall = px(metrics::SETTING_HEIGHT);
    let title = Rect {
        x,
        y: area.y + signed(Space::S.px(scale)),
        width,
        height: tall,
    };
    let arrow = px(metrics::TAB_HEIGHT);
    let close = Rect {
        x: x + signed(width.saturating_sub(arrow)),
        y: title.y + half_of_the_rest(tall, arrow),
        width: arrow,
        height: arrow,
    };
    let count = u32::try_from(view.rows.len()).unwrap_or(u32::MAX).max(1);
    // Under the rows go the keys and the version.
    let room = area.height.saturating_sub(tall * 3);
    let each = (room / count).clamp(arrow.min(tall), tall);
    let top = title.y + signed(tall + Space::S.px(scale));
    let value_wide = px(metrics::SETTING_VALUE).min(width / 2);
    let rows = (0..view.rows.len())
        .map(|at| {
            let y = top + signed(each * u32::try_from(at).unwrap_or(0));
            let area = Rect {
                x,
                y,
                width,
                height: each,
            };
            row_place(area, arrow, value_wide)
        })
        .collect();
    let under = top + signed(each * u32::try_from(view.rows.len()).unwrap_or(0));
    Places {
        title,
        close,
        rows,
        under,
    }
}

/// The parts of the row in `area`: its arrows, `arrow` wide, at both sides of
/// the room of its value, against the right.
fn row_place(area: Rect, arrow: u32, value_wide: u32) -> RowPlace {
    let button = |x| Rect {
        x,
        y: area.y + half_of_the_rest(area.height, arrow.min(area.height)),
        width: arrow,
        height: arrow.min(area.height),
    };
    let forward = button(area.x + signed(area.width.saturating_sub(arrow)));
    let value = Rect {
        x: forward.x - signed(value_wide),
        width: value_wide,
        ..area
    };
    RowPlace {
        area,
        back: button(value.x - signed(arrow)),
        value,
        forward,
    }
}

/// What a press on the screen asks: to close it, or to change a row. Its value
/// goes forward, as its right arrow does.
pub fn input(view: &SettingsView, area: Rect, scale: f32, pointer: &Pointer) -> Option<Action> {
    let at = pointer.position.filter(|_| pointer.pressed)?;
    let found = places(view, area, scale);
    if contains(found.close, at) {
        return Some(Action::CloseSettings);
    }
    found.rows.iter().enumerate().find_map(|(row, place)| {
        let back = contains(place.back, at);
        let forward = contains(place.forward, at) || contains(place.value, at);
        (back || forward).then_some(Action::ChangeSetting { row, forward })
    })
}

/// What drawing the screen's parts shares.
struct Screen<'a> {
    model: &'a Model,
    pointer: &'a Pointer,
    measure: &'a dyn TextMeasure,
}

impl Screen<'_> {
    fn ink(&self, font: UiFont, logical: f32, color: Rgb) -> Ink {
        Ink {
            font,
            size: metrics::px(logical, self.model.scale),
            color,
        }
    }

    fn raised(&self, area: Rect, color: Rgb, into: &mut DrawList) {
        into.rounded.push(Rounded {
            area,
            radius: metrics::px(metrics::TAB_RADIUS, self.model.scale),
            color,
        });
    }

    /// A button with an icon, lit under the mouse.
    fn button(&self, area: Rect, icon: Icon, into: &mut DrawList) {
        if self.pointer.position.is_some_and(|at| contains(area, at)) {
            self.raised(area, self.model.palette.card, into);
        }
        let color = self.model.palette.muted;
        let glyph = self.ink(UiFont::Icons, metrics::ADD_ICON, color);
        glyph.centred(icon, area, self.measure, into);
    }

    fn row(&self, place: &RowPlace, row: &SettingRow, chosen: bool, into: &mut DrawList) {
        let palette = self.model.palette;
        if chosen {
            self.raised(place.area, palette.raised, into);
        }
        let words = self.ink(UiFont::TEXT, metrics::TEXT, palette.text);
        let x = place.area.x + signed(Space::M.px(self.model.scale));
        words.beside(x, place.area, row.label.clone(), self.measure, into);
        self.button(place.back, Icon::Back, into);
        self.button(place.forward, Icon::Forward, into);
        let wide = self.measure.width(&row.value, words.font, words.size);
        let x = place.value.x + half_of_the_rest(place.value.width, wide);
        words.beside(x, place.value, row.value.clone(), self.measure, into);
    }

    /// What is said under the rows, one line each, from `at`.
    fn notes(&self, view: &SettingsView, at: Point, into: &mut DrawList) {
        let palette = self.model.palette;
        let dim = self.ink(UiFont::TEXT, metrics::SECONDARY_TEXT, palette.muted);
        let alarm = Ink {
            color: palette.warning,
            ..dim
        };
        let language = self.model.language;
        let keys = text(language, Text::SettingsKeys).to_string();
        let new_tabs = text(language, Text::SettingsNewTabs).to_string();
        let warning = view.warning.clone().map(|said| (said, alarm));
        let rest = [keys, new_tabs, view.version.clone()].map(|said| (said, dim));
        let line = self.measure.line_height(dim.font, dim.size);
        let step = signed(line + Space::Xs.px(self.model.scale));
        let mut y = at.1;
        for (said, letters) in warning.into_iter().chain(rest) {
            into.texts.push(letters.run((at.0, y), said));
            y += step;
        }
    }
}

pub fn draw(
    model: &Model,
    view: &SettingsView,
    area: Rect,
    pointer: &Pointer,
    measure: &dyn TextMeasure,
    into: &mut DrawList,
) {
    let found = places(view, area, model.scale);
    let screen = Screen {
        model,
        pointer,
        measure,
    };
    let title = screen.ink(
        TextStyle::ActiveAgent.font(),
        metrics::TITLE_TEXT,
        model.palette.text,
    );
    let said = text(model.language, Text::Settings).to_string();
    title.beside(found.title.x, found.title, said, measure, into);
    screen.button(found.close, Icon::Close, into);
    for (at, (place, row)) in found.rows.iter().zip(&view.rows).enumerate() {
        screen.row(place, row, at == view.chosen, into);
    }
    let x = found.title.x + signed(Space::M.px(model.scale));
    let y = found.under + signed(Space::M.px(model.scale));
    screen.notes(view, (x, y), into);
}

#[cfg(test)]
mod tests;
