//! The header of our own: two pieces on a strip that moves the window, one with
//! the tabs and one with the three buttons, and the edges that resize it.

use imperifex_domain::draw::{DrawList, Rect};
use imperifex_domain::ports::TextMeasure;
use imperifex_domain::theme::{Palette, Rgb};
use imperifex_domain::view::{Action, CursorIcon, Edge, Focus, Model, Point, Pointer};

use crate::metrics;
use crate::parts::focus_ring;

mod brand;
mod labels;
pub mod tabs;

pub fn height(scale: f32) -> u32 {
    metrics::px(metrics::TITLE_BAR_HEIGHT, scale)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Minimize,
    Maximize,
    Close,
}

impl Button {
    /// From left to right.
    pub const ALL: [Self; 3] = [Self::Minimize, Self::Maximize, Self::Close];

    fn action(self) -> Action {
        match self {
            Self::Minimize => Action::Minimize,
            Self::Maximize => Action::ToggleMaximize,
            Self::Close => Action::Close,
        }
    }
}

/// Where a button is: side by side against the right of the window.
pub fn button_area(button: Button, window_width: u32, scale: f32) -> Rect {
    let width = metrics::px(metrics::BUTTON_WIDTH, scale);
    let from_the_right: u32 = match button {
        Button::Close => 1,
        Button::Maximize => 2,
        Button::Minimize => 3,
    };
    let left = i64::from(window_width) - i64::from(width) * i64::from(from_the_right);
    Rect {
        x: i32::try_from(left).unwrap_or(0),
        y: 0,
        width,
        height: height(scale),
    }
}

/// What of the window's frame is at a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Zone {
    Edge(Edge),
    Button(Button),
    Strip,
    Below,
}

fn zone(model: &Model, at: Point) -> Zone {
    // A maximized window has no edges: its buttons reach the top of the screen.
    if let Some(edge) = (!model.maximized).then(|| edge(model, at)).flatten() {
        return Zone::Edge(edge);
    }
    if i64::from(at.1) >= i64::from(height(model.scale)) {
        return Zone::Below;
    }
    Button::ALL
        .into_iter()
        .find(|&button| contains(button_area(button, model.window.0, model.scale), at))
        .map_or(Zone::Strip, Zone::Button)
}

/// Whether `at` is beside the output of a program on the whole screen. There
/// it reaches the window's sides, and the mouse is its own: the window changes
/// width only from the bar over it and from the edge under it.
fn on_full_output(model: &Model, y: i32) -> bool {
    let edge = metrics::px(metrics::RESIZE_EDGE, model.scale);
    let bottom = model.window.1.saturating_sub(edge);
    model.full_screen && (i64::from(height(model.scale))..i64::from(bottom)).contains(&i64::from(y))
}

fn edge(model: &Model, at: Point) -> Option<Edge> {
    if on_full_output(model, at.1) {
        return None;
    }
    let size = i64::from(metrics::px(metrics::RESIZE_EDGE, model.scale));
    let (x, y) = (i64::from(at.0), i64::from(at.1));
    let (west, east) = (x < size, x >= i64::from(model.window.0) - size);
    let (north, south) = (y < size, y >= i64::from(model.window.1) - size);
    Some(match (north, south, west, east) {
        (true, _, true, _) => Edge::NorthWest,
        (true, _, _, true) => Edge::NorthEast,
        (_, true, true, _) => Edge::SouthWest,
        (_, true, _, true) => Edge::SouthEast,
        (true, ..) => Edge::North,
        (_, true, ..) => Edge::South,
        (_, _, true, _) => Edge::West,
        (_, _, _, true) => Edge::East,
        _ => return None,
    })
}

fn contains(area: Rect, at: Point) -> bool {
    let inside = |value: i32, start: i32, size: u32| {
        let offset = i64::from(value) - i64::from(start);
        (0..i64::from(size)).contains(&offset)
    };
    inside(at.0, area.x, area.width) && inside(at.1, area.y, area.height)
}

/// What the mouse asks of the window and its tabs, and the shape it takes.
pub fn input(
    model: &Model,
    pointer: &Pointer,
    measure: &dyn TextMeasure,
) -> (Option<Action>, CursorIcon) {
    let Some(at) = pointer.position else {
        return (None, CursorIcon::Default);
    };
    let zone = zone(model, at);
    let cursor = match zone {
        Zone::Edge(edge) => CursorIcon::Resize(edge),
        _ => CursorIcon::Default,
    };
    if let Zone::Edge(_) = zone {
        return (action(model, pointer, zone), cursor);
    }
    if let Some(asked) = tabs::menu_input(model, pointer, measure) {
        return (Some(asked), cursor);
    }
    let places = tabs::places(model, measure);
    // The other button on `+` asks for its profiles (P10).
    if pointer.right_click && places.at(at) == Some(tabs::Part::Add) {
        return (Some(Action::ToggleMenu), cursor);
    }
    if let Some(part) = places.at(at).filter(|_| !pointer.right_click) {
        return (tabs::action(part, &places, pointer), cursor);
    }
    (action(model, pointer, zone), cursor)
}

fn action(model: &Model, pointer: &Pointer, zone: Zone) -> Option<Action> {
    match zone {
        Zone::Edge(edge) => pointer.pressed.then_some(Action::Resize(edge)),
        // A button acts when released on it, if the press began there too.
        Zone::Button(button) => {
            let began_here = pointer
                .held_from
                .is_some_and(|from| self::zone(model, from) == zone);
            (pointer.released && began_here).then(|| button.action())
        }
        Zone::Strip if pointer.right_click => Some(Action::SystemMenu),
        Zone::Strip if pointer.double_click => Some(Action::ToggleMaximize),
        Zone::Strip => pointer.pressed.then_some(Action::Drag),
        Zone::Below => None,
    }
}

/// The strip, its tabs and its buttons, the one under the mouse lit.
pub fn draw(model: &Model, pointer: &Pointer, measure: &dyn TextMeasure, into: &mut DrawList) {
    let strip = Rect {
        x: 0,
        y: 0,
        width: model.window.0,
        height: height(model.scale),
    };
    into.rects.push((strip, model.palette.background));
    let places = tabs::places(model, measure);
    let content_end = places.end().unwrap_or_else(|| brand::end(model, measure));
    brand::draw(model, content_end, measure, into);
    tabs::draw(model, pointer, measure, into);
    let hovered = hovered(model, pointer);
    for button in Button::ALL {
        let area = button_area(button, model.window.0, model.scale);
        let lit = hovered == Some(button);
        let (back, ink) = colours(button, lit, model.focused, model.palette);
        if let Some(back) = back {
            into.rects.push((area, back));
        }
        labels::icon(button, model, area, ink, measure, into);
    }
    focus(model, &places, into);
}

/// The line inside the control of the header that has the keyboard.
fn focus(model: &Model, places: &tabs::Places, into: &mut DrawList) {
    let window = |button| Some(button_area(button, model.window.0, model.scale));
    let text = model.palette.text;
    let (area, color) = match model.focus {
        Focus::Terminal => (None, text),
        Focus::Tab => {
            let mut seen = places.tabs.iter();
            let active = seen.find(|place| place.tab == model.active_tab);
            (active.map(|place| place.area), model.palette.on_accent)
        }
        Focus::AddTab => (places.add, text),
        Focus::Minimize => (window(Button::Minimize), text),
        Focus::Maximize => (window(Button::Maximize), text),
        Focus::Close => (window(Button::Close), text),
    };
    if let Some(area) = area {
        focus_ring(area, model.scale, color, into);
    }
}

/// The menu of profiles and the help of the button the mouse rests on. They go
/// over everything else, so they are drawn last.
pub fn draw_help(model: &Model, pointer: &Pointer, measure: &dyn TextMeasure, into: &mut DrawList) {
    tabs::draw_menu(model, pointer, measure, into);
    if !pointer.rested {
        return;
    }
    if let Some(button) = hovered(model, pointer) {
        labels::help(button, model, measure, into);
    } else if let Some(at) = pointer.position.filter(|_| model.menu.is_none()) {
        labels::tab_help(model, at, measure, into);
    }
}

fn hovered(model: &Model, pointer: &Pointer) -> Option<Button> {
    match zone(model, pointer.position?) {
        Zone::Button(button) => Some(button),
        _ => None,
    }
}

/// The background of a button, when it has one, and the colour of its icon.
fn colours(button: Button, lit: bool, focused: bool, palette: &Palette) -> (Option<Rgb>, Rgb) {
    match (lit, button) {
        (true, Button::Close) => (Some(palette.close_hover), palette.on_close_hover),
        (true, _) => (Some(palette.card), palette.text),
        (false, _) if focused => (None, palette.text),
        (false, _) => (None, palette.muted),
    }
}

#[cfg(test)]
mod tests;
