//! The tabs of the strip, the buttons that open another and the menu of
//! profiles: where each is, how it looks and what the mouse asks of it.

use imperifex_domain::draw::{DrawList, Icon, Rect, UiFont};
use imperifex_domain::ports::TextMeasure;
use imperifex_domain::scale::{Height, IconSize, Space};
use imperifex_domain::theme::Rgb;
use imperifex_domain::type_style::TextStyle;
use imperifex_domain::view::{Action, Button as MouseButton, Model, Point, Pointer, RenamingView};

use super::{brand, contains, height};
use crate::metrics;
use crate::parts::piece;
use crate::text::{half_of_the_rest, Ink};

mod menu;
mod name;

pub use menu::{draw_menu, menu_input, menu_items};

/// Where a tab is, and the part of it that closes it: the padding after its
/// name, where a cross shows while the mouse is on the tab.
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

/// The room at each side of a tab's name.
fn padding(scale: f32) -> u32 {
    Space::Two.px(scale)
}

/// How wide each tab is, in `room`: as wide as its name up to a limit, and
/// when they do not fit, all as narrow as needed, down to their padding.
fn widths(model: &Model, room: u32, measure: &dyn TextMeasure) -> Vec<u32> {
    let narrowest = padding(model.scale) * 2;
    let widest = metrics::px(metrics::TAB_WIDEST, model.scale);
    let letters = TextStyle::Tab.px(model.scale);
    let natural: Vec<u32> = model
        .tabs
        .iter()
        .map(|name| {
            // As wide as when it is the one seen, so that none moves.
            let words = measure.width(name, TextStyle::TabActive.font(), letters);
            (narrowest + words).min(widest)
        })
        .collect();
    let count = u32::try_from(natural.len()).unwrap_or(u32::MAX);
    if natural.iter().sum::<u32>() <= room {
        return natural;
    }
    let share = (room / count.max(1)).max(narrowest);
    natural.into_iter().map(|width| width.min(share)).collect()
}

/// Where the tabs and their buttons go, side by side after the name. Those that
/// do not fit even as narrow as they get are left out. Some of the strip is
/// always left to move the window by.
pub fn places(model: &Model, measure: &dyn TextMeasure) -> Places {
    let scale = model.scale;
    let add_wide = Height::Control.px(scale);
    let more_wide = metrics::px(metrics::MORE_WIDTH, scale);
    let left = brand::end(model, measure);
    // The piece goes on for a button's width after the last, and then there is
    // the strip between the pieces.
    let after = add_wide + more_wide + Height::Control.px(scale) + Space::Two.px(scale);
    let end = brand::right_piece(model).x.saturating_sub(signed(after));
    let room = u32::try_from(end.saturating_sub(left)).unwrap_or(0);
    let place = |x, width| Rect {
        x,
        y: 0,
        width,
        height: height(scale),
    };
    let mut x = left;
    let mut found = Places::default();
    for width in widths(model, room, measure) {
        if x.saturating_add(signed(width)) > end {
            break;
        }
        let area = place(x, width);
        let close = Rect {
            x: x + signed(width.saturating_sub(padding(scale))),
            width: padding(scale),
            ..area
        };
        found.tabs.push(TabPlace { area, close });
        x += signed(width);
    }
    if !model.tabs.is_empty() && x <= end {
        found.add = Some(place(x, add_wide));
        found.more = Some(place(x + signed(add_wide), more_wide));
    }
    found
}

impl Places {
    /// Where the last thing of them ends.
    pub fn end(&self) -> Option<i32> {
        let last = self.more.or_else(|| self.tabs.last().map(|tab| tab.area))?;
        Some(last.x.saturating_add(signed(last.width)))
    }
}

/// The tabs and the two buttons after them, those under the mouse lit.
pub fn draw(model: &Model, pointer: &Pointer, measure: &dyn TextMeasure, into: &mut DrawList) {
    let places = places(model, measure);
    let over = pointer.position.and_then(|at| places.at(at));
    for (at, (place, name)) in places.tabs.iter().zip(&model.tabs).enumerate() {
        let hovered = matches!(over, Some(Part::Tab(found) | Part::Close(found)) if found == at);
        let state = State {
            active: at == model.active_tab,
            hovered,
            closing: over == Some(Part::Close(at)),
        };
        let field = model.renaming.as_ref().filter(|open| open.tab == at);
        draw_tab(model, *place, (name, field), state, measure, into);
    }
    let buttons = [
        (places.add, Part::Add, Icon::Add),
        (places.more, Part::More, Icon::More),
    ];
    for (area, part, icon) in buttons {
        let Some(area) = area else { continue };
        let open = part == Part::More && model.menu.is_some();
        if open || over == Some(part) {
            piece(area, model.palette.card, into);
        }
        let glyph = Ink {
            font: UiFont::Icons,
            size: metrics::px(metrics::ADD_ICON, model.scale),
            color: model.palette.text_secondary,
        };
        glyph.centred(icon, area, measure, into);
    }
}

#[derive(Debug, Clone, Copy)]
struct State {
    /// The tab seen.
    active: bool,
    hovered: bool,
    /// The mouse is on the part that closes it.
    closing: bool,
}

/// A tab: on the mint when it is the one seen, its name, and the cross while
/// the mouse is on it.
fn draw_tab(
    model: &Model,
    place: TabPlace,
    (words, field): (&str, Option<&RenamingView>),
    state: State,
    measure: &dyn TextMeasure,
    into: &mut DrawList,
) {
    let palette = model.palette;
    let color = match (state.active, state.hovered) {
        (true, _) => palette.on_accent,
        (false, true) => palette.text,
        (false, false) => palette.text_secondary,
    };
    if state.active {
        piece(place.area, palette.accent, into);
    }
    let style = if state.active {
        TextStyle::TabActive
    } else {
        TextStyle::Tab
    };
    let letters = Ink {
        font: style.font(),
        size: style.px(model.scale),
        color,
    };
    let room = place.area.width.saturating_sub(padding(model.scale) * 2);
    let at = place.area.x + signed(padding(model.scale));
    let where_it_goes = (at, place.area, room);
    if let Some(open) = field {
        let behind = if state.active {
            palette.accent
        } else {
            palette.panel
        };
        name::draw_field(model, open, (letters, behind), where_it_goes, measure, into);
    } else {
        name::draw(words, letters, where_it_goes, measure, into);
    }
    if state.hovered {
        draw_cross(model, place.close, color, state.closing, measure, into);
    }
}

fn draw_cross(
    model: &Model,
    area: Rect,
    color: Rgb,
    closing: bool,
    measure: &dyn TextMeasure,
    into: &mut DrawList,
) {
    let size = IconSize::Small.px(model.scale);
    let mut ink = color;
    if closing {
        let side = IconSize::Medium.px(model.scale);
        let behind = Rect {
            x: area.x + half_of_the_rest(area.width, side),
            y: area.y + half_of_the_rest(area.height, side),
            width: side,
            height: side,
        };
        piece(behind, model.palette.background, into);
        ink = model.palette.text;
    }
    let glyph = Ink {
        font: UiFont::Icons,
        size,
        color: ink,
    };
    glyph.centred(Icon::Close, area, measure, into);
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
