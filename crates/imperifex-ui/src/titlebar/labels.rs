//! What the bar's own buttons show: their icons, and the help of the one the
//! mouse rests on.

use imperifex_domain::draw::{DrawList, Icon, Rect, UiFont};
use imperifex_domain::i18n::{text, Text};
use imperifex_domain::ports::TextMeasure;
use imperifex_domain::space::Space;
use imperifex_domain::theme::Rgb;
use imperifex_domain::view::{Model, Point};

use super::tabs::{self, Part};
use super::{button_area, height, Button};
use crate::text::Ink;
use crate::{layout, metrics};

fn signed(pixels: u32) -> i32 {
    i32::try_from(pixels).unwrap_or(i32::MAX)
}

fn icon_of(button: Button, maximized: bool) -> Icon {
    match button {
        Button::Minimize => Icon::Minimize,
        Button::Maximize if maximized => Icon::Restore,
        Button::Maximize => Icon::Maximize,
        Button::Close => Icon::Close,
    }
}

/// The icon of a button, in the middle of its `area`.
pub fn icon(
    button: Button,
    model: &Model,
    area: Rect,
    color: Rgb,
    measure: &dyn TextMeasure,
    into: &mut DrawList,
) {
    let glyph = Ink {
        font: UiFont::Icons,
        size: metrics::px(metrics::BUTTON_ICON, model.scale),
        color,
    };
    glyph.centred(icon_of(button, model.maximized), area, measure, into);
}

fn help_of(button: Button, maximized: bool) -> Text {
    match button {
        Button::Minimize => Text::Minimize,
        Button::Maximize if maximized => Text::Restore,
        Button::Maximize => Text::Maximize,
        Button::Close => Text::Close,
    }
}

/// What a button of the window does, under it.
pub fn help(button: Button, model: &Model, measure: &dyn TextMeasure, into: &mut DrawList) {
    let said = text(model.language, help_of(button, model.maximized));
    let under = button_area(button, model.window.0, model.scale);
    boxed(said, under, model, measure, into);
}

/// The profile of the tab at `at`, or what the cross or `+` there do.
pub fn tab_help(model: &Model, at: Point, measure: &dyn TextMeasure, into: &mut DrawList) {
    let places = tabs::places(model, measure);
    let Some(part) = places.at(at) else { return };
    let area_of = |tab| places.tabs.iter().find(|place| place.tab == tab);
    let (said, under) = match part {
        Part::Tab(tab) => {
            let profile = model.tab_profiles.get(tab).map(String::as_str);
            (profile, area_of(tab).map(|place| place.area))
        }
        Part::Close(tab) => {
            let said = text(model.language, Text::CloseTabHelp);
            (Some(said), area_of(tab).map(|place| place.close))
        }
        Part::Add => (Some(text(model.language, Text::NewTabHelp)), places.add),
        Part::More => (None, None),
    };
    if let (Some(said), Some(under)) = (said, under) {
        boxed(said, under, model, measure, into);
    }
}

/// `said` in a box under `under` that does not leave the window.
fn boxed(said: &str, under: Rect, model: &Model, measure: &dyn TextMeasure, into: &mut DrawList) {
    let padding = Space::S.px(model.scale);
    let margin = Space::Xs.px(model.scale);
    let letters = Ink {
        font: UiFont::TEXT,
        size: metrics::px(metrics::SECONDARY_TEXT, model.scale),
        color: model.palette.text,
    };
    let width = measure.width(said, letters.font, letters.size) + padding * 2;
    let line = measure.line_height(letters.font, letters.size);
    // Centred under the button, and pushed left if it would stick out.
    let centred = i64::from(under.x) + (i64::from(under.width) - i64::from(width)) / 2;
    let furthest = i64::from(model.window.0) - i64::from(width) - i64::from(margin);
    let area = Rect {
        x: i32::try_from(centred.min(furthest).max(0)).unwrap_or(0),
        y: signed(height(model.scale) + margin),
        width,
        height: line + padding * 2,
    };
    into.floating_rects.push((area, model.palette.muted));
    let border = metrics::px(metrics::BORDER, model.scale).max(1);
    let inside = Rect {
        x: area.x + signed(border),
        y: area.y + signed(border),
        width: area.width.saturating_sub(border * 2),
        height: area.height.saturating_sub(border * 2),
    };
    into.floating_rects.push((inside, model.palette.raised));
    let place = layout::inset(area, Space::S, model.scale);
    into.floating_texts
        .push(letters.run((place.x, place.y), said.into()));
}
