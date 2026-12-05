//! The two pieces of the header and what the left one starts with: the logo and
//! the name of the program.

use imperifex_domain::draw::{DrawList, Icon, Rect, UiFont};
use imperifex_domain::ports::TextMeasure;
use imperifex_domain::scale::{Height, IconSize, Space};
use imperifex_domain::type_style::TextStyle;
use imperifex_domain::view::Model;

use super::{button_area, height, Button};
use crate::metrics;
use crate::parts::piece;
use crate::text::Ink;

fn signed(pixels: u32) -> i32 {
    i32::try_from(pixels).unwrap_or(i32::MAX)
}

/// The name of the program, left out where the tabs need the room.
fn name(model: &Model) -> String {
    if model.window.0 < metrics::px(metrics::NAME_FROM, model.scale) {
        String::new()
    } else if TextStyle::AppName.capitals() {
        model.title.to_uppercase()
    } else {
        model.title.clone()
    }
}

fn name_x(scale: f32) -> i32 {
    signed(Space::Two.px(scale) + IconSize::Medium.px(scale) + Space::One.px(scale))
}

/// Where the first tab starts: after the logo and the name.
pub fn end(model: &Model, measure: &dyn TextMeasure) -> i32 {
    let style = TextStyle::AppName;
    let said = name(model);
    if said.is_empty() {
        let logo = Space::Two.px(model.scale) * 2 + IconSize::Medium.px(model.scale);
        return signed(logo);
    }
    let wide = measure.width(&said, style.font(), style.px(model.scale));
    name_x(model.scale).saturating_add(signed(wide + Space::Two.px(model.scale)))
}

/// The piece of the right: some of it before the buttons of the window.
pub fn right_piece(model: &Model) -> Rect {
    let padding = Height::Control.px(model.scale);
    let buttons = button_area(Button::Minimize, model.window.0, model.scale).x;
    let x = buttons.saturating_sub(signed(padding)).max(0);
    Rect {
        x,
        y: 0,
        width: model.window.0.saturating_sub(x.unsigned_abs()),
        height: height(model.scale),
    }
}

/// Both pieces, the left one up to `content_end` and as much as a button
/// after it, and in it the logo and the name.
pub fn draw(model: &Model, content_end: i32, measure: &dyn TextMeasure, into: &mut DrawList) {
    let scale = model.scale;
    let palette = model.palette;
    let padded = content_end.saturating_add(signed(Height::Control.px(scale)));
    let left = Rect {
        x: 0,
        y: 0,
        width: u32::try_from(padded).unwrap_or(0).min(model.window.0),
        height: height(scale),
    };
    piece(left, palette.panel, into);
    piece(right_piece(model), palette.panel, into);
    let logo = Ink {
        font: UiFont::Icons,
        size: IconSize::Medium.px(scale),
        color: palette.accent,
    };
    let at = signed(Space::Two.px(scale));
    logo.beside(at, left, Icon::Logo.character().to_string(), measure, into);
    let letters = Ink {
        font: TextStyle::AppName.font(),
        size: TextStyle::AppName.px(scale),
        color: if model.focused {
            palette.text
        } else {
            palette.text_secondary
        },
    };
    letters.beside(name_x(scale), left, name(model), measure, into);
}
