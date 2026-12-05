//! The menus that hang from the header: of the profiles, under `+`, and of the
//! tabs that do not fit, under their button.

use imperifex_domain::draw::{DrawList, Rect, UiFont};
use imperifex_domain::i18n::{text, Text};
use imperifex_domain::ports::TextMeasure;
use imperifex_domain::space::Space;
use imperifex_domain::view::{Action, MenuView, Model, Pointer};

use super::{places, signed, Part, Places};
use crate::metrics;
use crate::text::{half_of_the_rest, Ink};
use crate::titlebar::{contains, height};

/// What the open menu lists, and what each of them asks: the profiles and after
/// them the settings, or the tabs that do not fit.
fn entries(model: &Model, places: &Places) -> Vec<(String, Action)> {
    match &model.menu {
        None => Vec::new(),
        Some(MenuView::Profiles(names)) => {
            let profiles = names.iter().enumerate();
            let mut found: Vec<_> = profiles
                .map(|(at, name)| (name.clone(), Action::NewTab(Some(at))))
                .collect();
            let settings = text(model.language, Text::Settings).into();
            found.push((settings, Action::OpenSettings));
            found
        }
        Some(MenuView::HiddenTabs) => {
            let hidden = places.hidden.iter();
            hidden
                .filter_map(|&at| Some((model.tabs.get(at)?.clone(), Action::SelectTab(at))))
                .collect()
        }
    }
}

/// The button the open menu hangs from, and what asks to close it.
fn owner(model: &Model) -> Option<(Part, Action)> {
    Some(match model.menu.as_ref()? {
        MenuView::Profiles(_) => (Part::Add, Action::ToggleMenu),
        MenuView::HiddenTabs => (Part::More, Action::ToggleHiddenTabs),
    })
}

/// Where each name of the open menu is: under its button, one over the other,
/// and pushed in if they would leave the window.
fn items(model: &Model, places: &Places, measure: &dyn TextMeasure) -> Vec<(Rect, String, Action)> {
    let listed = entries(model, places);
    let button = match owner(model) {
        Some((Part::More, _)) => places.more,
        _ => places.add,
    };
    let Some(button) = button else {
        return Vec::new();
    };
    let scale = model.scale;
    let letters = metrics::px(metrics::TEXT, scale);
    let longest = listed
        .iter()
        .map(|(name, _)| measure.width(name, UiFont::TEXT, letters))
        .max()
        .unwrap_or(0);
    let margin = Space::Xs.px(scale);
    let width = (longest + Space::M.px(scale) * 2).max(metrics::px(metrics::MENU_WIDTH, scale));
    let tall = metrics::px(metrics::TAB_HEIGHT, scale);
    // Room for the margin around the names, the border, and as much as the
    // margin again to the window's side.
    let border = metrics::px(metrics::BORDER, scale).max(1);
    let furthest = signed(model.window.0.saturating_sub(width + margin * 3 + border));
    let x = button.x.min(furthest).max(0) + signed(margin);
    let top = height(scale) + margin * 2;
    let place = |(at, (name, asks)): (u32, (String, Action))| {
        let area = Rect {
            x,
            y: signed(top + tall * at),
            width,
            height: tall,
        };
        (area, name, asks)
    };
    (0..).zip(listed).map(place).collect()
}

/// Where each name of the open menu is.
pub fn menu_items(model: &Model, measure: &dyn TextMeasure) -> Vec<Rect> {
    let found = items(model, &places(model, measure), measure);
    found.into_iter().map(|(area, ..)| area).collect()
}

/// The open menu, over everything else.
pub fn draw_menu(model: &Model, pointer: &Pointer, measure: &dyn TextMeasure, into: &mut DrawList) {
    let items = items(model, &places(model, measure), measure);
    let (Some((first, ..)), Some((last, ..))) = (items.first(), items.last()) else {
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
    for (item, name, _) in &items {
        if pointer.position.is_some_and(|at| contains(*item, at)) {
            into.floating_rects.push((*item, model.palette.card));
        }
        let at = (
            item.x + signed(Space::M.px(model.scale)),
            item.y + half_of_the_rest(item.height, line),
        );
        into.floating_texts.push(letters.run(at, name.clone()));
    }
}

/// What a press asks while a menu is open: that of the name under the mouse, or
/// else to close it. A press on its own button waits for the release.
pub fn menu_input(model: &Model, pointer: &Pointer, measure: &dyn TextMeasure) -> Option<Action> {
    let (button, close) = owner(model)?;
    let at = pointer.position.filter(|_| pointer.pressed)?;
    let places = places(model, measure);
    let chosen = items(model, &places, measure)
        .into_iter()
        .find(|&(area, ..)| contains(area, at));
    if let Some((.., asks)) = chosen {
        return Some(asks);
    }
    (places.at(at) != Some(button)).then_some(close)
}
