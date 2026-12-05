//! A chip: a word on a fill, two rems tall. It is not pressed.

use imperifex_domain::draw::{DrawList, Rect};
use imperifex_domain::ports::TextMeasure;
use imperifex_domain::scale::{Height, Space};
use imperifex_domain::type_style::TextStyle;
use imperifex_domain::view::{Model, Point};

use super::{letters, piece, signed};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// «Waits for you».
    Accent,
    Neutral,
    /// A command that failed.
    Fail,
}

/// How wide the chip that says `said` is.
pub fn width(model: &Model, said: &str, measure: &dyn TextMeasure) -> u32 {
    let style = TextStyle::Chip;
    let words = measure.width(said, style.font(), style.px(model.scale));
    words.saturating_add(Space::Half.px(model.scale) * 2)
}

/// A chip with its top left corner at `at`; says where it went.
pub fn draw(
    model: &Model,
    at: Point,
    said: &str,
    kind: Kind,
    measure: &dyn TextMeasure,
    into: &mut DrawList,
) -> Rect {
    let palette = model.palette;
    let (fill, ink) = match kind {
        Kind::Accent => (palette.accent, palette.on_accent),
        Kind::Neutral => (palette.background, palette.text),
        Kind::Fail => (palette.fail_chip, palette.on_fail_chip),
    };
    let area = Rect {
        x: at.0,
        y: at.1,
        width: width(model, said, measure),
        height: Height::Chip.px(model.scale),
    };
    piece(area, fill, into);
    let x = area.x + signed(Space::Half.px(model.scale));
    letters(TextStyle::Chip, model.scale, ink).beside(x, area, said.into(), measure, into);
    area
}
