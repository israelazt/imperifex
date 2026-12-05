//! A button, three rems tall, of a word or an icon. With the mouse on it, it is
//! seen at 75 %, with no transition; hidden, it is neither drawn nor pressed.

use imperifex_domain::draw::{DrawList, Icon, Rect, UiFont};
use imperifex_domain::ports::TextMeasure;
use imperifex_domain::scale::IconSize;
use imperifex_domain::theme::{faded, Rgb};
use imperifex_domain::type_style::TextStyle;
use imperifex_domain::view::{Action, Model, Pointer};

use super::{contains, focus_ring, letters, piece};
use crate::text::{half_of_the_rest, Ink};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The one action meant: on the mint.
    Primary,
    Neutral,
    /// Only its words.
    Text,
    /// Only its words, small: what can be done with a block.
    Action,
    /// Only its icon.
    Icon,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Content<'a> {
    Words(&'a str),
    Icon(Icon),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct State {
    pub hidden: bool,
    /// It has the keyboard.
    pub focused: bool,
}

/// A button in `area`, on `behind`; what it asks when it is pressed.
pub struct Button<'a> {
    pub area: Rect,
    pub content: Content<'a>,
    pub kind: Kind,
    pub state: State,
    pub behind: Rgb,
    pub asks: Action,
}

impl Button<'_> {
    pub fn draw(
        self,
        model: &Model,
        pointer: &Pointer,
        measure: &dyn TextMeasure,
        into: &mut DrawList,
    ) -> Option<Action> {
        if self.state.hidden {
            return None;
        }
        let palette = model.palette;
        let over = pointer.position.is_some_and(|at| contains(self.area, at));
        let (fill, ink) = match self.kind {
            Kind::Primary => (Some(palette.accent), palette.on_accent),
            Kind::Neutral => (Some(palette.background), palette.text),
            Kind::Text | Kind::Action | Kind::Icon => (None, palette.text),
        };
        let seen = |color| {
            if over {
                faded(color, self.behind)
            } else {
                color
            }
        };
        if let Some(fill) = fill {
            piece(self.area, seen(fill), into);
        }
        match self.content {
            Content::Words(words) => {
                let style = if self.kind == Kind::Action {
                    TextStyle::Meta
                } else {
                    TextStyle::Button
                };
                let ink = letters(style, model.scale, seen(ink));
                let wide = measure.width(words, ink.font, ink.size);
                let x = self.area.x + half_of_the_rest(self.area.width, wide);
                ink.beside(x, self.area, words.into(), measure, into);
            }
            Content::Icon(icon) => {
                let ink = Ink {
                    font: UiFont::Icons,
                    size: IconSize::Small.px(model.scale),
                    color: seen(ink),
                };
                ink.centred(icon, self.area, measure, into);
            }
        }
        if self.state.focused {
            focus_ring(self.area, model.scale, ink, into);
        }
        (over && pointer.pressed).then_some(self.asks)
    }
}
