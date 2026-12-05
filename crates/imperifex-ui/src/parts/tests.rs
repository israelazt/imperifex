use imperifex_domain::draw::{DrawList, Icon, Rect};
use imperifex_domain::theme::{faded, palette, Theme};
use imperifex_domain::view::{Action, Model, Pointer};

use super::button::{Button, Content, Kind, State};
use super::chip;
use super::*;
use crate::testing::{model, FixedWidth};

fn rect(x: i32, y: i32, width: u32, height: u32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

fn at_scale(scale: f32) -> Model {
    Model { scale, ..model() }
}

#[test]
fn a_chip_is_two_rems_tall_with_half_a_rem_at_each_side_of_its_word() {
    let model = at_scale(1.5);
    let mut list = DrawList::default();
    let area = chip::draw(
        &model,
        (10, 20),
        "ab",
        chip::Kind::Fail,
        &FixedWidth,
        &mut list,
    );
    // Letters of 24, as wide as that in the fake font.
    assert_eq!(area, rect(10, 20, 72, 48));
    assert_eq!(list.rects, [(area, model.palette.fail_chip)]);
    let word = &list.texts[0];
    assert_eq!(
        (word.x, word.size, word.color),
        (22, 24, model.palette.on_fail_chip)
    );
}

fn button(kind: Kind, state: State) -> Button<'static> {
    Button {
        area: rect(0, 0, 100, 48),
        content: Content::Words("ok"),
        kind,
        state,
        behind: palette(Theme::Dark).panel,
        asks: Action::Close,
    }
}

fn mouse(x: i32, pressed: bool) -> Pointer {
    Pointer {
        position: Some((x, 10)),
        pressed,
        ..Pointer::default()
    }
}

#[test]
fn a_button_is_asked_only_when_pressed_on_it_and_fades_with_the_mouse_on_it() {
    let model = model();
    let drawn = |pointer: &Pointer| {
        let mut list = DrawList::default();
        let asked =
            button(Kind::Primary, State::default()).draw(&model, pointer, &FixedWidth, &mut list);
        (asked, list.rects[0].1)
    };
    let accent = model.palette.accent;
    assert_eq!(drawn(&mouse(500, true)), (None, accent));
    let lit = faded(accent, model.palette.panel);
    assert_eq!(drawn(&mouse(50, false)), (None, lit));
    assert_eq!(drawn(&mouse(50, true)), (Some(Action::Close), lit));
}

#[test]
fn a_hidden_button_is_neither_drawn_nor_pressed() {
    let state = State {
        hidden: true,
        ..State::default()
    };
    let mut list = DrawList::default();
    let asked =
        button(Kind::Neutral, state).draw(&model(), &mouse(50, true), &FixedWidth, &mut list);
    assert_eq!((asked, list), (None, DrawList::default()));
}

#[test]
fn only_words_and_icons_have_no_fill_and_the_focus_is_a_line_inside() {
    let model = model();
    let focused = State {
        focused: true,
        ..State::default()
    };
    let mut list = DrawList::default();
    let mut icon = button(Kind::Icon, focused);
    icon.content = Content::Icon(Icon::Add);
    icon.draw(&model, &Pointer::default(), &FixedWidth, &mut list);
    // The four sides of the line, 6 inside and 2 thick, and nothing else.
    let areas: Vec<Rect> = list.rects.iter().map(|&(area, _)| area).collect();
    assert_eq!(
        areas,
        [
            rect(6, 6, 88, 2),
            rect(6, 40, 88, 2),
            rect(6, 6, 2, 36),
            rect(92, 6, 2, 36)
        ]
    );
    assert_eq!(list.texts[0].size, 16);
}

#[test]
fn marks_are_small_squares_and_bars_of_the_scale() {
    let mut list = DrawList::default();
    mark(
        4,
        rect(0, 0, 100, 48),
        1.0,
        palette(Theme::Dark).dim,
        &mut list,
    );
    block_mark(0, 30, 1.5, palette(Theme::Dark).fail_mark, &mut list);
    let areas: Vec<Rect> = list.rects.iter().map(|&(area, _)| area).collect();
    assert_eq!(areas, [rect(4, 20, 8, 8), rect(0, 30, 12, 72)]);
    // Too small for a line inside: none.
    let mut list = DrawList::default();
    focus_ring(
        rect(0, 0, 14, 14),
        1.0,
        palette(Theme::Dark).text,
        &mut list,
    );
    assert!(list.rects.is_empty());
}
