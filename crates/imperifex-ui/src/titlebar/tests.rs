use imperifex_domain::draw::{Icon, TextRun, UiFont};
use imperifex_domain::i18n::Language;
use imperifex_domain::theme::{palette, Theme};

use super::*;
use crate::testing::FixedWidth;

fn model(scale: f32, maximized: bool) -> Model {
    Model {
        title: "Imperifex".into(),
        tab_profiles: vec!["PowerShell".into()],
        tabs: vec!["PowerShell".into()],
        active_tab: 0,
        renaming: None,
        menu: None,
        focus: Default::default(),
        settings: None,
        search: None,
        on_link: false,
        language: Language::Spanish,
        palette: palette(Theme::Dark),
        scale,
        window: (1000, 600),
        maximized,
        focused: true,
        full_screen: false,
        reduced_motion: false,
        high_contrast: false,
        notice: Vec::new(),
        editor: None,
        toast: None,
        blocks: Vec::new(),
    }
}

fn at(x: i32, y: i32) -> Pointer {
    Pointer {
        position: Some((x, y)),
        ..Pointer::default()
    }
}

fn pressed(x: i32, y: i32) -> Pointer {
    Pointer {
        pressed: true,
        held_from: Some((x, y)),
        ..at(x, y)
    }
}

fn released(from: (i32, i32), x: i32, y: i32) -> Pointer {
    Pointer {
        released: true,
        held_from: Some(from),
        ..at(x, y)
    }
}

fn asked(model: &Model, pointer: &Pointer) -> Option<Action> {
    input(model, pointer, &FixedWidth).0
}

#[test]
fn the_three_buttons_sit_against_the_right_at_the_windows_scale() {
    let areas = |scale| Button::ALL.map(|button| button_area(button, 1000, scale));
    let found = areas(1.0).map(|area| (area.x, area.width, area.height));
    assert_eq!(found, [(856, 48, 48), (904, 48, 48), (952, 48, 48)]);
    let found = areas(1.25).map(|area| (area.x, area.width, area.height));
    assert_eq!(found, [(820, 60, 60), (880, 60, 60), (940, 60, 60)]);
}

#[test]
fn a_button_acts_on_release_where_the_press_began() {
    let model = model(1.0, false);
    for (x, action) in [
        (880, Action::Minimize),
        (930, Action::ToggleMaximize),
        (970, Action::Close),
    ] {
        assert_eq!(asked(&model, &pressed(x, 20)), None);
        assert_eq!(asked(&model, &released((x, 20), x, 20)), Some(action));
    }
}

#[test]
fn a_release_after_pressing_elsewhere_does_nothing() {
    let model = model(1.0, false);
    assert_eq!(asked(&model, &released((880, 20), 970, 20)), None);
    assert_eq!(asked(&model, &released((300, 20), 970, 20)), None);
    assert_eq!(asked(&model, &released((970, 20), 970, 200)), None);
}

#[test]
fn the_strip_drags_maximizes_with_two_clicks_and_has_the_menu() {
    let model = model(1.0, false);
    assert_eq!(asked(&model, &pressed(700, 20)), Some(Action::Drag));
    let double = Pointer {
        double_click: true,
        ..pressed(700, 20)
    };
    assert_eq!(asked(&model, &double), Some(Action::ToggleMaximize));
    let right = Pointer {
        right_click: true,
        ..at(700, 20)
    };
    assert_eq!(asked(&model, &right), Some(Action::SystemMenu));
    assert_eq!(asked(&model, &at(700, 20)), None);
    assert_eq!(asked(&model, &pressed(700, 48)), None);
}

#[test]
fn the_eight_pixels_of_each_edge_resize_and_say_so_with_the_cursor() {
    let model = model(1.0, false);
    for ((x, y), edge) in [
        ((500, 7), Edge::North),
        ((500, 592), Edge::South),
        ((7, 300), Edge::West),
        ((992, 300), Edge::East),
        ((0, 0), Edge::NorthWest),
        ((999, 0), Edge::NorthEast),
        ((0, 599), Edge::SouthWest),
        ((999, 599), Edge::SouthEast),
    ] {
        let found = input(&model, &pressed(x, y), &FixedWidth);
        let expected = (Some(Action::Resize(edge)), CursorIcon::Resize(edge));
        assert_eq!(found, expected, "{x},{y}");
    }
    assert_eq!(
        input(&model, &at(500, 8), &FixedWidth).1,
        CursorIcon::Default
    );
    assert_eq!(
        input(&model, &at(8, 300), &FixedWidth).1,
        CursorIcon::Default
    );
}

#[test]
fn beside_a_program_on_the_whole_screen_the_mouse_is_its_own() {
    let full = Model {
        full_screen: true,
        ..model(1.0, false)
    };
    // The first and the last column, from under the title bar, which ends at
    // 48, to over the 8 of the edge at the bottom.
    for point in [(0, 48), (3, 300), (999, 300), (7, 571)] {
        let found = input(&full, &pressed(point.0, point.1), &FixedWidth);
        assert_eq!(found, (None, CursorIcon::Default), "{point:?}");
        let asked = crate::frame(&full, &pressed(point.0, point.1), &FixedWidth).actions;
        assert!(matches!(asked[..], [Action::Output(_)]), "{point:?}");
    }
    // Beside the bar, over it and at the bottom, it still changes the size.
    for ((x, y), edge) in [
        ((3, 20), Edge::West),
        ((500, 3), Edge::North),
        ((500, 595), Edge::South),
        ((3, 595), Edge::SouthWest),
        ((999, 0), Edge::NorthEast),
        ((997, 595), Edge::SouthEast),
    ] {
        let found = asked(&full, &pressed(x, y));
        assert_eq!(found, Some(Action::Resize(edge)), "{x},{y}");
    }
}

#[test]
fn a_maximized_window_has_no_edges_and_its_corner_closes() {
    let model = model(1.0, true);
    let found = input(&model, &released((999, 0), 999, 0), &FixedWidth);
    assert_eq!(found, (Some(Action::Close), CursorIcon::Default));
    assert_eq!(asked(&model, &pressed(700, 0)), Some(Action::Drag));
}

fn drawn(model: &Model, pointer: &Pointer) -> DrawList {
    let mut list = DrawList::default();
    draw(model, pointer, &FixedWidth, &mut list);
    draw_help(model, pointer, &FixedWidth, &mut list);
    list
}

fn background_of(list: &DrawList, area: Rect) -> Option<Rgb> {
    list.rects
        .iter()
        .find(|(found, _)| *found == area)
        .map(|&(_, colour)| colour)
}

#[test]
fn only_the_button_under_the_mouse_is_lit_and_close_turns_red() {
    let model = model(1.0, false);
    let area = |button| button_area(button, 1000, 1.0);
    let over_close = drawn(&model, &at(970, 20));
    let red = Some(model.palette.close_hover);
    assert_eq!(background_of(&over_close, area(Button::Close)), red);
    assert_eq!(background_of(&over_close, area(Button::Minimize)), None);
    let over_minimize = drawn(&model, &at(880, 20));
    let card = Some(model.palette.card);
    assert_eq!(background_of(&over_minimize, area(Button::Minimize)), card);
    assert_eq!(background_of(&over_minimize, area(Button::Close)), None);
}

#[test]
fn moving_over_the_strip_does_not_change_what_is_drawn() {
    let model = model(1.0, false);
    let away = drawn(&model, &Pointer::default());
    assert_eq!(drawn(&model, &at(700, 20)), away);
    assert_eq!(drawn(&model, &at(500, 300)), away);
}

/// Those of the window's buttons.
fn icons(list: &DrawList) -> Vec<&TextRun> {
    list.texts
        .iter()
        .filter(|run| run.font == UiFont::Icons && run.x >= 856)
        .collect()
}

#[test]
fn each_button_has_its_icon_in_its_middle_and_maximized_offers_to_restore() {
    let characters = |list: &DrawList| {
        let all: String = icons(list).iter().map(|run| run.text.clone()).collect();
        all
    };
    let of = |icons: [Icon; 3]| icons.map(Icon::character).iter().collect::<String>();
    let normal = drawn(&model(1.0, false), &Pointer::default());
    let expected = of([Icon::Minimize, Icon::Maximize, Icon::Close]);
    assert_eq!(characters(&normal), expected);
    let maximized = drawn(&model(1.0, true), &Pointer::default());
    let expected = of([Icon::Minimize, Icon::Restore, Icon::Close]);
    assert_eq!(characters(&maximized), expected);
    // The fake font's icon is 16 wide and 20 high, in a button of 48 by 48.
    let found: Vec<_> = icons(&normal).iter().map(|run| (run.x, run.y)).collect();
    assert_eq!(found, [(872, 14), (920, 14), (968, 14)]);
}

#[test]
fn the_header_is_two_pieces_and_the_left_one_starts_with_the_logo_and_the_name() {
    let model = model(1.0, false);
    let found = drawn(&model, &Pointer::default());
    // The name is 180 wide in the fake font: the tabs start at 284, and the
    // left piece ends a button after the last thing in it.
    let pieces: Vec<Rect> = found
        .rects
        .iter()
        .filter(|(_, colour)| *colour == model.palette.panel)
        .map(|&(area, _)| area)
        .collect();
    let piece = |x, width| Rect {
        x,
        y: 0,
        width,
        height: 48,
    };
    assert_eq!(pieces, [piece(0, 600), piece(808, 192)]);
    let said: Vec<_> = found.texts[..3]
        .iter()
        .map(|run| (run.text.clone(), run.x, run.size))
        .collect();
    let logo = Icon::Logo.character().to_string();
    let expected = [
        (logo, 32, 24),
        ("IMPERIFEX".into(), 72, 20),
        ("PowerS…".into(), 316, 20),
    ];
    assert_eq!(said, expected);
    assert_eq!(
        background_of(&found, piece(284, 220)),
        Some(model.palette.accent)
    );
}

#[test]
fn the_header_grows_with_the_windows_scale() {
    let found = drawn(&model(1.25, false), &Pointer::default());
    let name = &found.texts[1];
    assert_eq!((name.x, name.size), (90, 25));
    assert!(found.rects.iter().all(|(area, _)| area.height == 60));
}

#[test]
fn there_are_no_tabs_or_their_buttons_without_a_shell() {
    let none = Model {
        tab_profiles: Vec::new(),
        tabs: Vec::new(),
        ..model(1.0, false)
    };
    let found = drawn(&none, &Pointer::default());
    assert_eq!(
        found.texts.len(),
        5,
        "the logo, the name and the icons of the window's buttons"
    );
}

mod tabs;

#[test]
fn the_icon_that_closes_turns_white_on_its_red() {
    let model = model(1.0, false);
    let found = drawn(&model, &at(970, 20));
    let close = icons(&found)[2];
    assert_eq!(close.color, model.palette.on_close_hover);
}

#[test]
fn without_focus_the_name_and_the_icons_dim() {
    let colours = |focused| {
        let model = Model {
            focused,
            ..model(1.0, false)
        };
        let list = drawn(&model, &Pointer::default());
        let name = list.texts[1].color;
        let buttons: Vec<Rgb> = icons(&list).iter().map(|run| run.color).collect();
        (name, buttons)
    };
    let found = model(1.0, false).palette;
    assert_eq!(colours(true), (found.text, vec![found.text; 3]));
    let dim = found.text_secondary;
    assert_eq!(colours(false), (dim, vec![dim; 3]));
}

fn resting(x: i32, y: i32) -> Pointer {
    Pointer {
        rested: true,
        ..at(x, y)
    }
}

fn help_in(list: &DrawList) -> Option<&TextRun> {
    list.floating_texts.first()
}

#[test]
fn a_mouse_resting_on_a_button_is_told_what_it_does_in_the_chosen_language() {
    for (language, maximized, x, said) in [
        (Language::Spanish, false, 880, "Minimizar"),
        (Language::Spanish, false, 930, "Maximizar"),
        (Language::Spanish, true, 930, "Restaurar"),
        (Language::English, false, 970, "Close"),
    ] {
        let model = Model {
            language,
            ..model(1.0, maximized)
        };
        let found = drawn(&model, &resting(x, 20));
        let help = help_in(&found).map(|run| run.text.as_str());
        assert_eq!(help, Some(said));
    }
}

#[test]
fn the_help_waits_for_the_rest_and_is_only_for_buttons() {
    let model = model(1.0, false);
    assert_eq!(help_in(&drawn(&model, &at(930, 20))), None);
    assert_eq!(help_in(&drawn(&model, &resting(700, 20))), None);
    assert_eq!(help_in(&drawn(&model, &resting(930, 200))), None);
}

#[test]
fn the_help_stays_inside_the_window_under_the_bar() {
    let spanish = model(1.0, false);
    let english = Model {
        language: Language::English,
        ..spanish.clone()
    };
    // "Minimize" is 128 wide and its box 144: centred under its button.
    let found = drawn(&english, &resting(880, 20));
    assert_eq!(help_in(&found).map(|run| (run.x, run.y)), Some((816, 60)));
    // "Cerrar" is 96 and its box 112: centred it would stick out, so it is
    // pushed in to leave 4.
    let found = drawn(&spanish, &resting(970, 20));
    let help = found.floating_rects[0].0;
    assert_eq!((help.x, help.width, help.y), (884, 112, 52));
}
