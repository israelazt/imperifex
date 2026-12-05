//! The menu of profiles, under its button.

use imperifex_domain::draw::{DrawList, Rect, UiFont};
use imperifex_domain::i18n::{text, Text};
use imperifex_domain::ports::TextMeasure;
use imperifex_domain::space::Space;
use imperifex_domain::view::{Action, Model, Pointer};

use super::{places, signed, Part};
use crate::metrics;
use crate::text::{half_of_the_rest, Ink};
use crate::titlebar::{contains, height};

/// What the open menu lists: the profiles and, after them, the settings.
fn menu_names(model: &Model) -> Option<Vec<String>> {
    let mut names = model.menu.clone()?;
    names.push(text(model.language, Text::Settings).into());
    Some(names)
}

/// Where each name of the open menu is: under its button, one over the other,
/// and pushed in if they would leave the window.
pub fn menu_items(model: &Model, measure: &dyn TextMeasure) -> Vec<Rect> {
    let Some(names) = menu_names(model) else {
        return Vec::new();
    };
    let Some(more) = places(model, measure).more else {
        return Vec::new();
    };
    let scale = model.scale;
    let letters = metrics::px(metrics::TEXT, scale);
    let longest = names
        .iter()
        .map(|name| measure.width(name, UiFont::TEXT, letters))
        .max()
        .unwrap_or(0);
    let margin = Space::Xs.px(scale);
    let width = (longest + Space::M.px(scale) * 2).max(metrics::px(metrics::MENU_WIDTH, scale));
    let tall = metrics::px(metrics::TAB_HEIGHT, scale);
    // Room for the margin around the names, the border, and as much as the
    // margin again to the window's side.
    let border = metrics::px(metrics::BORDER, scale).max(1);
    let furthest = signed(model.window.0.saturating_sub(width + margin * 3 + border));
    let x = more.x.min(furthest).max(0) + signed(margin);
    let top = height(scale) + margin * 2;
    (0..names.len())
        .map(|at| Rect {
            x,
            y: signed(top + tall * u32::try_from(at).unwrap_or(0)),
            width,
            height: tall,
        })
        .collect()
}

/// The open menu, over everything else.
pub fn draw_menu(model: &Model, pointer: &Pointer, measure: &dyn TextMeasure, into: &mut DrawList) {
    let items = menu_items(model, measure);
    let (Some(names), Some(first), Some(last)) = (menu_names(model), items.first(), items.last())
    else {
        return;
    };
    let margin = Space::Xs.px(model.scale);
    let bottom = last.y + signed(last.height);
    let inside = Rect {
        x: first.x - signed(margin),
        y: first.y - signed(margin),
        width: first.width + margin * 2,
        height: u32::try_from(bottom - first.y).unwrap_or(0) + margin * 2,
    };
    let border = metrics::px(metrics::BORDER, model.scale).max(1);
    let outside = Rect {
        x: inside.x - signed(border),
        y: inside.y - signed(border),
        width: inside.width + border * 2,
        height: inside.height + border * 2,
    };
    into.floating_rects.push((outside, model.palette.muted));
    into.floating_rects.push((inside, model.palette.raised));
    let letters = Ink {
        font: UiFont::TEXT,
        size: metrics::px(metrics::TEXT, model.scale),
        color: model.palette.text,
    };
    let line = measure.line_height(letters.font, letters.size);
    for (item, name) in items.iter().zip(&names) {
        if pointer.position.is_some_and(|at| contains(*item, at)) {
            into.floating_rects.push((*item, model.palette.line));
        }
        let at = (
            item.x + signed(Space::M.px(model.scale)),
            item.y + half_of_the_rest(item.height, line),
        );
        into.floating_texts.push(letters.run(at, name.clone()));
    }
}

/// What a press asks while the menu is open: the tab of the name under the
/// mouse, or else to close it. Its own button closes it too.
pub fn menu_input(model: &Model, pointer: &Pointer, measure: &dyn TextMeasure) -> Option<Action> {
    model.menu.as_ref()?;
    let at = pointer.position.filter(|_| pointer.pressed)?;
    let items = menu_items(model, measure);
    if let Some(chosen) = items.iter().position(|&item| contains(item, at)) {
        let settings = chosen + 1 == items.len();
        return Some(if settings {
            Action::OpenSettings
        } else {
            Action::NewTab(Some(chosen))
        });
    }
    // The button of the menu closes it when the press on it is let go of.
    let on_its_button = places(model, measure).at(at) == Some(Part::More);
    (!on_its_button).then_some(Action::ToggleMenu)
}
