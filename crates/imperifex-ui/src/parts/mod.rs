//! The parts of the Arena style: rectangles and text, no cuts and no rounded
//! corners (D1). Each adds to the list what it draws, and a part that can be
//! pressed says what the mouse asks.

pub mod button;
pub mod chip;
pub mod toast;

use imperifex_domain::draw::{DrawList, Rect};
use imperifex_domain::scale::{focus_inset, Height, Space, Stroke};
use imperifex_domain::theme::Rgb;
use imperifex_domain::type_style::TextStyle;
use imperifex_domain::view::Point;

use crate::text::Ink;

/// A rectangle of background: the pieces of the header, cards, bars.
pub fn piece(area: Rect, color: Rgb, into: &mut DrawList) {
    into.rects.push((area, color));
}

/// A square of half a rem with its left side at `x`, halfway down `area`.
pub fn mark(x: i32, area: Rect, scale: f32, color: Rgb, into: &mut DrawList) {
    let side = Space::Half.px(scale);
    let y = area
        .y
        .saturating_add(crate::text::half_of_the_rest(area.height, side));
    let square = Rect {
        x,
        y,
        width: side,
        height: side,
    };
    into.rects.push((square, color));
}

/// The bar at the left of a block that failed, is chosen or runs: half a rem by
/// three, from `top`.
pub fn block_mark(x: i32, top: i32, scale: f32, color: Rgb, into: &mut DrawList) {
    let bar = Rect {
        x,
        y: top,
        width: Space::Half.px(scale),
        height: Height::Control.px(scale),
    };
    into.rects.push((bar, color));
}

/// The line that says a control has the keyboard: inside it, in the colour of
/// its text.
pub fn focus_ring(area: Rect, scale: f32, color: Rgb, into: &mut DrawList) {
    let inset = focus_inset(scale);
    let thick = Stroke::Focus.px(scale);
    let wide = area.width.saturating_sub(inset.saturating_mul(2));
    let tall = area.height.saturating_sub(inset.saturating_mul(2));
    if wide < thick * 2 || tall < thick * 2 {
        return;
    }
    let (x, y) = (area.x + signed(inset), area.y + signed(inset));
    let side = |x, y, width, height| {
        let line = Rect {
            x,
            y,
            width,
            height,
        };
        (line, color)
    };
    into.rects.extend([
        side(x, y, wide, thick),
        side(x, y + signed(tall - thick), wide, thick),
        side(x, y, thick, tall),
        side(x + signed(wide - thick), y, thick, tall),
    ]);
}

/// The letters of a kind of text at the window's scale.
fn letters(style: TextStyle, scale: f32, color: Rgb) -> Ink {
    Ink {
        font: style.font(),
        size: style.px(scale),
        color,
    }
}

fn signed(pixels: u32) -> i32 {
    i32::try_from(pixels).unwrap_or(i32::MAX)
}

fn contains(area: Rect, at: Point) -> bool {
    let inside = |value: i32, start: i32, size: u32| {
        let offset = i64::from(value) - i64::from(start);
        (0..i64::from(size)).contains(&offset)
    };
    inside(at.0, area.x, area.width) && inside(at.1, area.y, area.height)
}

#[cfg(test)]
mod tests;
