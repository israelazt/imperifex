//! The tabs of the strip, the buttons that open another and the menu of
//! profiles: where each is, how it looks and what the mouse asks of it.

use imperifex_domain::draw::{DrawList, Icon, Rect, Rounded, UiFont};
use imperifex_domain::i18n::{text, Text};
use imperifex_domain::ports::TextMeasure;
use imperifex_domain::space::Space;
use imperifex_domain::type_style::TextStyle;
use imperifex_domain::view::{Action, Button as MouseButton, Model, Point, Pointer, RenamingView};

use super::{button_area, contains, height, Button};

mod name;
use crate::metrics;
use crate::text::{half_of_the_rest, Ink};

/// Where a tab is, and the part of it that closes it: that of its icon, which
/// turns into a cross while the mouse is on the tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TabPlace {
    pub area: Rect,
    pub close: Rect,
}

/// Where everything of the strip that is not a button of the window is.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Places {
    /// Those that fit, from the first.
    pub tabs: Vec<TabPlace>,
    /// The button that opens the usual tab, and that of the menu.
    pub add: Option<Rect>,
    pub more: Option<Rect>,
}

/// What of them is at a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Tab(usize),
    Close(usize),
    Add,
    More,
}

impl Places {
    pub fn at(&self, point: Point) -> Option<Part> {
        let on_tab = self.tabs.iter().enumerate().find_map(|(at, tab)| {
            let part = if contains(tab.close, point) {
                Part::Close(at)
            } else {
                Part::Tab(at)
            };
            contains(tab.area, point).then_some(part)
        });
        let on = |area: Option<Rect>| area.is_some_and(|area| contains(area, point));
        on_tab
            .or_else(|| on(self.add).then_some(Part::Add))
            .or_else(|| on(self.more).then_some(Part::More))
    }
}

fn signed(pixels: u32) -> i32 {
    i32::try_from(pixels).unwrap_or(i32::MAX)
}

/// The measures of a tab at the window's scale.
#[derive(Clone, Copy)]
struct Sizes {
    padding: u32,
    gap: u32,
    between: u32,
    icon: u32,
    letters: u32,
}

fn sizes(scale: f32) -> Sizes {
    Sizes {
        padding: Space::M.px(scale),
        gap: Space::S.px(scale),
        between: Space::Xs.px(scale),
        icon: metrics::px(metrics::TAB_ICON, scale),
        letters: metrics::px(metrics::TAB_TEXT, scale),
    }
}

/// How wide each tab is, in `room`: as wide as its name up to a limit, and
/// when they do not fit, all as narrow as needed, down to their icon.
fn widths(model: &Model, room: u32, measure: &dyn TextMeasure) -> Vec<u32> {
    let sizes = sizes(model.scale);
    let narrowest = sizes.padding * 2 + sizes.icon;
    let widest = metrics::px(metrics::TAB_WIDEST, model.scale);
    let natural: Vec<u32> = model
        .tabs
        .iter()
        .map(|name| {
            let words = measure.width(name, UiFont::TEXT, sizes.letters);
            (narrowest + sizes.gap + words).min(widest)
        })
        .collect();
    let count = u32::try_from(natural.len()).unwrap_or(u32::MAX);
    let betweens = sizes.between.saturating_mul(count);
    let needed = natural.iter().sum::<u32>().saturating_add(betweens);
    if needed <= room {
        return natural;
    }
    let share = (room.saturating_sub(betweens) / count.max(1)).max(narrowest);
    natural.into_iter().map(|width| width.min(share)).collect()
}

/// Where the tabs and their buttons go, from the left. Those that do not fit
/// even as narrow as they get are left out. Some of the strip is always left to
/// move the window by.
pub fn places(model: &Model, measure: &dyn TextMeasure) -> Places {
    let scale = model.scale;
    let sizes = sizes(scale);
    let tall = metrics::px(metrics::TAB_HEIGHT, scale);
    let add_wide = metrics::px(metrics::ADD_WIDTH, scale);
    let more_wide = metrics::px(metrics::MORE_WIDTH, scale);
    let left = signed(Space::S.px(scale));
    let buttons = button_area(Button::Minimize, model.window.0, scale).x;
    let end = buttons.saturating_sub(signed(Space::Xl.px(scale) + add_wide + more_wide));
    let room = u32::try_from(end.saturating_sub(left)).unwrap_or(0);
    let y = half_of_the_rest(height(scale), tall);
    let place = |x, width| Rect {
        x,
        y,
        width,
        height: tall,
    };
    let mut x = left;
    let mut found = Places::default();
    for width in widths(model, room, measure) {
        if x.saturating_add(signed(width)) > end {
            break;
        }
        let area = place(x, width);
        let close = Rect {
            width: sizes.padding + sizes.icon + sizes.gap / 2,
            ..area
        };
        found.tabs.push(TabPlace { area, close });
        x += signed(width + sizes.between);
    }
    if !model.tabs.is_empty() && x <= end.saturating_add(signed(sizes.between)) {
        found.add = Some(place(x, add_wide));
        found.more = Some(place(x + signed(add_wide), more_wide));
    }
    found
}

fn background(area: Rect, scale: f32, color: imperifex_domain::theme::Rgb) -> Rounded {
    Rounded {
        area,
        radius: metrics::px(metrics::TAB_RADIUS, scale),
        color,
    }
}

/// The tabs and the two buttons after them, those under the mouse lit.
pub fn draw(model: &Model, pointer: &Pointer, measure: &dyn TextMeasure, into: &mut DrawList) {
    let places = places(model, measure);
    let over = pointer.position.and_then(|at| places.at(at));
    for (at, (place, name)) in places.tabs.iter().zip(&model.tabs).enumerate() {
        let active = at == model.active_tab;
        if active {
            into.rounded
                .push(background(place.area, model.scale, model.palette.raised));
        }
        let hovered = matches!(over, Some(Part::Tab(found) | Part::Close(found)) if found == at);
        let closing = over == Some(Part::Close(at));
        let field = model.renaming.as_ref().filter(|open| open.tab == at);
        draw_tab(
            model,
            *place,
            (name, field),
            (active, hovered, closing),
            measure,
            into,
        );
    }
    let buttons = [
        (places.add, Part::Add, Icon::Add),
        (places.more, Part::More, Icon::More),
    ];
    for (area, part, icon) in buttons {
        let Some(area) = area else { continue };
        let open = part == Part::More && model.menu.is_some();
        if open || over == Some(part) {
            into.rounded
                .push(background(area, model.scale, model.palette.raised));
        }
        let glyph = Ink {
            font: UiFont::Icons,
            size: metrics::px(metrics::ADD_ICON, model.scale),
            color: model.palette.muted,
        };
        glyph.centred(icon, area, measure, into);
    }
}

/// The icon and the name of a tab; `state` says whether it is the one seen,
/// whether the mouse is on it and whether on the part that closes it.
fn draw_tab(
    model: &Model,
    place: TabPlace,
    (words, field): (&str, Option<&RenamingView>),
    (active, hovered, closing): (bool, bool, bool),
    measure: &dyn TextMeasure,
    into: &mut DrawList,
) {
    let sizes = sizes(model.scale);
    let color = if active && model.focused {
        model.palette.text
    } else {
        model.palette.muted
    };
    let icon_area = Rect {
        x: place.area.x + signed(sizes.padding),
        width: sizes.icon,
        ..place.area
    };
    if closing {
        let side = sizes.icon + sizes.between * 2;
        let behind = Rect {
            x: icon_area.x - signed(sizes.between),
            y: place.area.y + half_of_the_rest(place.area.height, side),
            width: side,
            height: side,
        };
        let mut lit = background(behind, model.scale, model.palette.card);
        lit.radius = metrics::px(metrics::BLOCK_RADIUS, model.scale);
        into.rounded.push(lit);
    }
    let (icon, size) = if hovered {
        (Icon::Close, metrics::px(metrics::BUTTON_ICON, model.scale))
    } else {
        (Icon::Shell, sizes.icon)
    };
    let glyph = Ink {
        font: UiFont::Icons,
        size,
        color,
    };
    glyph.centred(icon, icon_area, measure, into);
    let used = sizes.padding * 2 + sizes.icon + sizes.gap;
    let room = place.area.width.saturating_sub(used);
    let at = icon_area.x + signed(sizes.icon + sizes.gap);
    let where_it_goes = (at, place.area, room);
    if let Some(open) = field {
        name::draw_field(model, open, where_it_goes, measure, into);
        return;
    }
    let letters = Ink {
        font: tab_font(active),
        size: sizes.letters,
        color,
    };
    name::draw(words, letters, where_it_goes, measure, into);
}

/// That of a tab's name: heavier for the one seen.
fn tab_font(active: bool) -> UiFont {
    if active {
        TextStyle::TabActive.font()
    } else {
        TextStyle::Tab.font()
    }
}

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

/// What the mouse asks of a part of the strip: a tab is gone to at once, and
/// the buttons act when let go of where they were pressed.
pub fn action(part: Part, places: &Places, pointer: &Pointer) -> Option<Action> {
    let middle = pointer.other == Some((MouseButton::Middle, true));
    if let Part::Tab(tab) | Part::Close(tab) = part {
        if middle {
            return Some(Action::CloseTab(tab));
        }
    }
    if let Part::Tab(tab) = part {
        // The first press of the two already went to it.
        let asked = if pointer.double_click {
            Action::RenameTab(tab)
        } else {
            Action::SelectTab(tab)
        };
        return pointer.pressed.then_some(asked);
    }
    let began_here = pointer
        .held_from
        .is_some_and(|from| places.at(from) == Some(part));
    if !(pointer.released && began_here) {
        return None;
    }
    match part {
        Part::Tab(_) => None,
        Part::Close(tab) => Some(Action::CloseTab(tab)),
        Part::Add => Some(Action::NewTab(None)),
        Part::More => Some(Action::ToggleMenu),
    }
}
