//! A short notice: centred under the header, in the colours turned around. It
//! floats and the mouse goes through it.

use imperifex_domain::draw::{shortened, DrawList, Rect};
use imperifex_domain::ports::TextMeasure;
use imperifex_domain::scale::{Height, Space};
use imperifex_domain::type_style::TextStyle;
use imperifex_domain::view::Model;

use super::{letters, signed};
use crate::text::half_of_the_rest;

pub fn draw(model: &Model, measure: &dyn TextMeasure, into: &mut DrawList) {
    let Some(said) = &model.toast else { return };
    let scale = model.scale;
    let ink = letters(TextStyle::Toast, scale, model.palette.panel);
    let padding = Space::Two.px(scale);
    let room = model.window.0.saturating_sub(padding * 4);
    let wide = |text: &str| measure.width(text, ink.font, ink.size);
    let said = shortened(said, &|text| wide(text) <= room);
    if said.is_empty() {
        return;
    }
    let line = measure.line_height(ink.font, ink.size);
    let width = wide(&said) + padding * 2;
    let area = Rect {
        x: half_of_the_rest(model.window.0, width),
        y: signed(Height::TwoLines.px(scale)),
        width,
        height: (line + Space::Half.px(scale) * 2).max(Height::Control.px(scale)),
    };
    into.floating_rects.push((area, model.palette.text));
    let at = (
        area.x + signed(padding),
        area.y + half_of_the_rest(area.height, line),
    );
    into.floating_texts.push(ink.run(at, said));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{model, FixedWidth};

    fn drawn(model: &Model) -> DrawList {
        let mut list = DrawList::default();
        draw(model, &FixedWidth, &mut list);
        list
    }

    #[test]
    fn it_floats_centred_under_the_header_with_the_colours_turned_around() {
        let model = Model {
            toast: Some("copied".into()),
            ..model()
        };
        let found = drawn(&model);
        // Six letters of 20 and 32 at each side, in a window 800 wide.
        let area = Rect {
            x: 308,
            y: 64,
            width: 184,
            height: 48,
        };
        assert_eq!(found.floating_rects, [(area, model.palette.text)]);
        let words = &found.floating_texts[0];
        assert_eq!((words.x, words.y), (340, 76));
        assert_eq!(words.color, model.palette.panel);
        assert!(found.rects.is_empty() && found.texts.is_empty());
    }

    #[test]
    fn a_long_one_is_cut_to_stay_in_the_window_and_none_draws_nothing() {
        let long = Model {
            toast: Some("x".repeat(100)),
            ..model()
        };
        let (area, _) = drawn(&long).floating_rects[0];
        assert!(area.x >= 32 && area.width <= 736, "{area:?}");
        assert_eq!(drawn(&model()), DrawList::default());
    }
}
