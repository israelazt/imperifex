//! The tabs of the header, the buttons after them and their menus: where each is, how it looks and what the mouse asks of it.

use imperifex_domain::draw::{DrawList, Icon, Rect, UiFont};
use imperifex_domain::i18n::{fill, Text};
use imperifex_domain::ports::TextMeasure;
use imperifex_domain::scale::{Height, IconSize, Space};
use imperifex_domain::theme::Rgb;
use imperifex_domain::type_style::TextStyle;
use imperifex_domain::view::{
    Action, Button as MouseButton, MenuView, Model, Point, Pointer, RenamingView,
};

use super::{brand, contains, height};
use crate::metrics;
use crate::parts::piece;
use crate::text::{half_of_the_rest, Ink};

mod fit;
mod menu;
mod name;

pub use menu::{draw_menu, menu_input, menu_items};

/// Where a tab is, and the part of it that closes it: the padding after its
/// name, where a cross shows while the mouse is on the tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TabPlace {
    /// Which of the tabs it is.
    pub tab: usize,
    pub area: Rect,
    pub close: Rect,
}

/// Where everything of the header's left piece is, after the name.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Places {
    /// Those that are seen.
    pub tabs: Vec<TabPlace>,
    /// Those that do not fit.
    pub hidden: Vec<usize>,
    /// The button that lists them, and the one that opens another tab.
    pub more: Option<Rect>,
    pub add: Option<Rect>,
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
        let on_tab = self.tabs.iter().find_map(|tab| {
            let part = if contains(tab.close, point) {
                Part::Close(tab.tab)
            } else {
                Part::Tab(tab.tab)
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

/// What the button of the tabs that do not fit says.
fn more_label(model: &Model, hidden: usize) -> String {
    fill(model.language, Text::MoreTabs, &[&hidden])
}

fn more_width(model: &Model, measure: &dyn TextMeasure) -> u32 {
    let style = TextStyle::Tab;
    let said = more_label(model, model.tabs.len());
    let words = measure.width(&said, style.font(), style.px(model.scale));
    words + Space::One.px(model.scale) * 2
}

/// Where the tabs and their buttons go, side by side after the name. Some of
/// the strip is always left to move the window by.
pub fn places(model: &Model, measure: &dyn TextMeasure) -> Places {
    let scale = model.scale;
    let add_wide = Height::Control.px(scale);
    let left = brand::end(model, measure);
    // The piece goes on for a button's width after the last, and then there is
    // the strip between the pieces.
    let after = add_wide + Height::Control.px(scale) + Space::Two.px(scale);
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
    let more = more_width(model, measure);
    let seen = fit::fit(model, room, more, measure);
    for (tab, &width) in (seen.first..).zip(&seen.widths) {
        let area = place(x, width);
        let close = Rect {
            x: x + signed(width.saturating_sub(padding(scale))),
            width: padding(scale),
            ..area
        };
        found.tabs.push(TabPlace { tab, area, close });
        x += signed(width);
    }
    let last = seen.first + seen.widths.len();
    found.hidden = (0..seen.first).chain(last..model.tabs.len()).collect();
    if !found.hidden.is_empty() {
        found.more = Some(place(x, more));
        x += signed(more);
    }
    if !model.tabs.is_empty() {
        found.add = Some(place(x, add_wide));
    }
    found
}

impl Places {
    /// Where the last thing of them ends.
    pub fn end(&self) -> Option<i32> {
        let last = self.add.or_else(|| self.tabs.last().map(|tab| tab.area))?;
        Some(last.x.saturating_add(signed(last.width)))
    }
}

/// The tabs and the buttons after them, those under the mouse lit.
pub fn draw(model: &Model, pointer: &Pointer, measure: &dyn TextMeasure, into: &mut DrawList) {
    let places = places(model, measure);
    let over = pointer.position.and_then(|at| places.at(at));
    for place in &places.tabs {
        let at = place.tab;
        let hovered = matches!(over, Some(Part::Tab(found) | Part::Close(found)) if found == at);
        let state = State {
            active: at == model.active_tab,
            hovered,
            closing: over == Some(Part::Close(at)),
        };
        let field = model.renaming.as_ref().filter(|open| open.tab == at);
        let name = model.tabs.get(at).map_or("", String::as_str);
        draw_tab(model, *place, (name, field), state, measure, into);
    }
    draw_buttons(model, &places, over, measure, into);
}

/// The button of the tabs that do not fit and the one that opens another.
fn draw_buttons(
    model: &Model,
    places: &Places,
    over: Option<Part>,
    measure: &dyn TextMeasure,
    into: &mut DrawList,
) {
    let color = model.palette.text_secondary;
    let lit = |area, part, open: bool, into: &mut DrawList| {
        if open || over == Some(part) {
            piece(area, model.palette.card, into);
        }
    };
    if let Some(area) = places.more {
        let open = model.menu == Some(MenuView::HiddenTabs);
        lit(area, Part::More, open, into);
        let letters = Ink {
            font: TextStyle::Tab.font(),
            size: TextStyle::Tab.px(model.scale),
            color,
        };
        let said = more_label(model, places.hidden.len());
        let wide = measure.width(&said, letters.font, letters.size);
        let x = area.x + half_of_the_rest(area.width, wide);
        letters.beside(x, area, said, measure, into);
    }
    if let Some(area) = places.add {
        let open = matches!(model.menu, Some(MenuView::Profiles(_)));
        lit(area, Part::Add, open, into);
        let glyph = Ink {
            font: UiFont::Icons,
            size: metrics::px(metrics::ADD_ICON, model.scale),
            color,
        };
        glyph.centred(Icon::Add, area, measure, into);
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
        Part::More => Some(Action::ToggleHiddenTabs),
    }
}
