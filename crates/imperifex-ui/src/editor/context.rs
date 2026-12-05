//! The row over the command: the folder of the shell, its branch and how many
//! changes it has; and at the right why a command was not sent.

use imperifex_domain::draw::{DrawList, Rect};
use imperifex_domain::i18n::{fill, text, Text};
use imperifex_domain::ports::TextMeasure;
use imperifex_domain::scale::Space;
use imperifex_domain::type_style::TextStyle;
use imperifex_domain::view::{EditorView, Model};

use super::signed;
use crate::text::Ink;

pub fn draw(
    model: &Model,
    view: &EditorView,
    row: Rect,
    measure: &dyn TextMeasure,
    into: &mut DrawList,
) {
    let palette = model.palette;
    let ink = |color| Ink {
        font: TextStyle::Meta.font(),
        size: TextStyle::Meta.px(model.scale),
        color,
    };
    // A shell that has not said where it is still has its prompt.
    let place = view.folder.clone().or_else(|| view.prompt.last().cloned());
    let changes = view.changes.map(|count| match count {
        1 => text(model.language, Text::ChangesOne).to_string(),
        _ => fill(model.language, Text::ChangesMany, &[&count]),
    });
    let said = [
        (place, palette.accent_text),
        (view.branch.clone(), palette.text_secondary),
        (changes, palette.text_secondary),
    ];
    let mut x = row.x;
    for (words, color) in said {
        let Some(words) = words else { continue };
        let wide = ink(color).beside(x, row, words, measure, into);
        x = x.saturating_add(signed(wide + Space::One.px(model.scale)));
    }
    if view.refused {
        let why = text(model.language, Text::EditorRefused);
        let ink = ink(palette.warning);
        let wide = measure.width(why, ink.font, ink.size);
        let end = row.x.saturating_add(signed(row.width));
        let at = end.saturating_sub(signed(wide)).max(x);
        ink.beside(at, row, why.into(), measure, into);
    }
}
