//! The tabs, the buttons after them and the menu of profiles.

use imperifex_domain::theme::Rgb;
use imperifex_domain::view::{Button as MouseButton, RenamingView};

use super::*;
use crate::titlebar::tabs::{menu_items, places, TabPlace};

/// A window 1000 wide with these tabs, the one at `active` seen.
fn with_tabs(names: &[&str], active: usize) -> Model {
    Model {
        tabs: names.iter().map(|name| (*name).into()).collect(),
        active_tab: active,
        ..model(1.0, false)
    }
}

fn two() -> Model {
    with_tabs(&["uno", "dos"], 0)
}

fn with_menu() -> Model {
    Model {
        menu: Some(vec!["Windows PowerShell".into(), "WSL".into()]),
        ..two()
    }
}

fn middle_of(area: Rect) -> (i32, i32) {
    let half = |side: u32| i32::try_from(side / 2).expect("small");
    (area.x + half(area.width), area.y + half(area.height))
}

/// Where the name of the tab at `at` is.
fn on_name(model: &Model, at: usize) -> (i32, i32) {
    let TabPlace { area, close } = places(model, &FixedWidth).tabs[at];
    let end = area.x + i32::try_from(area.width).expect("small");
    let from = close.x + i32::try_from(close.width).expect("small");
    ((from + end) / 2, 20)
}

fn on_icon(model: &Model, at: usize) -> (i32, i32) {
    middle_of(places(model, &FixedWidth).tabs[at].close)
}

fn click(model: &Model, (x, y): (i32, i32)) -> Option<Action> {
    asked(model, &released((x, y), x, y))
}

fn press(model: &Model, (x, y): (i32, i32)) -> Option<Action> {
    asked(model, &pressed(x, y))
}

#[test]
fn the_tabs_go_side_by_side_and_the_two_buttons_after_the_last() {
    let found = places(&two(), &FixedWidth);
    let [first, second] = [found.tabs[0].area, found.tabs[1].area];
    assert_eq!(first.x, 8);
    assert_eq!(second.x, 8 + i32::try_from(first.width).expect("small") + 4);
    let add = found.add.expect("the button");
    assert_eq!(
        add.x,
        second.x + i32::try_from(second.width).expect("small") + 4
    );
    assert_eq!((add.width, add.height), (32, 32));
    let more = found.more.expect("the menu's");
    assert_eq!((more.x, more.width), (add.x + 32, 24));
}

#[test]
fn when_they_do_not_fit_they_get_narrower_and_some_strip_is_left() {
    let names: Vec<String> = (0..9).map(|at| format!("a long name {at}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let model = with_tabs(&names, 0);
    let found = places(&model, &FixedWidth);
    assert_eq!(found.tabs.len(), 9);
    let widths: Vec<u32> = found.tabs.iter().map(|tab| tab.area.width).collect();
    assert!(widths.iter().all(|&width| width == widths[0]), "{widths:?}");
    // The minimize button starts at 862: 24 of strip are left before it.
    let more = found.more.expect("the menu's");
    assert!(more.x + 24 <= 862 - 24, "{more:?}");
    let list = drawn(&model, &Pointer::default());
    let cut = list.texts.iter().filter(|run| run.text.ends_with('…'));
    assert_eq!(cut.count(), 9);
}

#[test]
fn with_far_too_many_those_left_out_are_not_drawn() {
    let names = ["x"; 60];
    let found = places(&with_tabs(&names, 0), &FixedWidth);
    assert!(found.tabs.len() < 60 && !found.tabs.is_empty());
    assert!(found.tabs.iter().all(|tab| tab.area.width == 38));
}

#[test]
fn a_press_goes_to_a_tab_and_does_not_move_the_window() {
    let model = two();
    assert_eq!(
        press(&model, on_name(&model, 1)),
        Some(Action::SelectTab(1))
    );
}

#[test]
fn its_icon_or_the_middle_button_close_a_tab() {
    let model = two();
    let icon = on_icon(&model, 1);
    assert_eq!(press(&model, icon), None, "not until it is let go of");
    assert_eq!(click(&model, icon), Some(Action::CloseTab(1)));
    // Pressed on one place and let go of on another is nothing.
    let (x, y) = on_icon(&model, 0);
    assert_eq!(asked(&model, &released(icon, x, y)), None);
    let (x, y) = on_name(&model, 0);
    let middle = Pointer {
        other: Some((MouseButton::Middle, true)),
        ..at(x, y)
    };
    assert_eq!(asked(&model, &middle), Some(Action::CloseTab(0)));
}

#[test]
fn under_the_mouse_the_icon_of_a_tab_is_the_cross_that_closes_it() {
    let model = two();
    let icons_of = |pointer: &Pointer| {
        let list = drawn(&model, pointer);
        let shells = Icon::Shell.character().to_string();
        let tabs = list.texts.iter().filter(|run| run.text == shells);
        tabs.count()
    };
    assert_eq!(icons_of(&Pointer::default()), 2);
    let (x, y) = on_name(&model, 1);
    assert_eq!(icons_of(&at(x, y)), 1);
}

#[test]
fn only_the_tab_seen_is_raised() {
    let model = with_tabs(&["uno", "dos"], 1);
    let list = drawn(&model, &Pointer::default());
    let places = places(&model, &FixedWidth);
    let raised: Vec<Rect> = list.rounded.iter().map(|found| found.area).collect();
    assert_eq!(raised, [places.tabs[1].area]);
}

#[test]
fn the_buttons_after_the_tabs_open_one_and_the_menu() {
    let model = two();
    let found = places(&model, &FixedWidth);
    let add = middle_of(found.add.expect("add"));
    assert_eq!(click(&model, add), Some(Action::NewTab(None)));
    let more = middle_of(found.more.expect("more"));
    assert_eq!(click(&model, more), Some(Action::ToggleMenu));
}

#[test]
fn the_open_menu_opens_the_name_pressed_and_any_other_press_closes_it() {
    let model = with_menu();
    let items = menu_items(&model, &FixedWidth);
    assert_eq!(items.len(), 3, "two profiles and the settings");
    assert_eq!(
        press(&model, middle_of(items[2])),
        Some(Action::OpenSettings)
    );
    assert!(items[0].y >= 40, "under the bar");
    assert_eq!(
        press(&model, middle_of(items[1])),
        Some(Action::NewTab(Some(1)))
    );
    for elsewhere in [(500, 300), on_name(&model, 1), (600, 20)] {
        let found = press(&model, elsewhere);
        assert_eq!(found, Some(Action::ToggleMenu), "{elsewhere:?}");
    }
    // On its own button, the press waits and letting go closes it.
    let more = middle_of(places(&model, &FixedWidth).more.expect("more"));
    assert_eq!(press(&model, more), None);
    assert_eq!(click(&model, more), Some(Action::ToggleMenu));
}

#[test]
fn the_menu_floats_with_its_names_and_stays_inside_the_window() {
    let model = with_menu();
    let list = drawn(&model, &Pointer::default());
    let said: Vec<_> = list
        .floating_texts
        .iter()
        .map(|run| run.text.as_str())
        .collect();
    assert_eq!(said, ["Windows PowerShell", "WSL", "Ajustes"]);
    // So many tabs that the menu's button is against the window's buttons.
    let names = ["a name long enough"; 6];
    let wide = Model {
        window: (640, 600),
        menu: model.menu,
        ..with_tabs(&names, 0)
    };
    let list = drawn(&wide, &Pointer::default());
    // Its outermost box, border included, ends inside the window.
    let (outside, _) = list.floating_rects[0];
    let right = outside.x + i32::try_from(outside.width).expect("small");
    assert!(outside.x >= 0 && right < 640, "{outside:?}");
}

#[test]
fn a_second_press_on_a_tab_asks_to_name_it_and_one_on_its_icon_does_not() {
    let model = two();
    let (x, y) = on_name(&model, 1);
    let again = Pointer {
        double_click: true,
        ..pressed(x, y)
    };
    assert_eq!(asked(&model, &again), Some(Action::RenameTab(1)));
    assert_eq!(press(&model, (x, y)), Some(Action::SelectTab(1)));
    let (x, y) = on_icon(&model, 1);
    let again = Pointer {
        double_click: true,
        ..pressed(x, y)
    };
    assert_eq!(asked(&model, &again), None);
}

/// The same two tabs, the first being named.
fn naming(text: &str, selected: bool) -> Model {
    Model {
        renaming: Some(RenamingView {
            tab: 0,
            text: text.into(),
            selected,
        }),
        ..two()
    }
}

fn said(model: &Model) -> Vec<String> {
    let list = drawn(model, &Pointer::default());
    list.texts.iter().map(|run| run.text.clone()).collect()
}

fn painted(model: &Model, color: Rgb) -> Option<Rect> {
    let list = drawn(model, &Pointer::default());
    let found = list.rounded.iter().find(|one| one.color == color);
    found.map(|one| one.area)
}

#[test]
fn the_field_takes_the_names_place_without_moving_the_tabs() {
    let model = naming("api", true);
    assert_eq!(places(&model, &FixedWidth), places(&two(), &FixedWidth));
    assert!(said(&model).contains(&"api".to_string()));
    assert!(!said(&model).contains(&"uno".to_string()));
    // Selected, the colour of a selection is behind it; else the cursor is
    // after it.
    let selection = model.palette.text_selection;
    assert!(painted(&model, selection).is_some());
    let written = naming("api", false);
    assert_eq!(painted(&written, selection), None);
    let cursor = painted(&written, written.palette.accent).expect("the cursor");
    assert_eq!(cursor.width, 2);
}

#[test]
fn of_a_long_name_being_written_the_end_is_seen_and_it_stays_in_its_tab() {
    let model = naming("abcdefghijklmnopqrstuvwxyz0123456789-fin", false);
    let shown = said(&model);
    // The tab is no wider than with its name, `uno`: three letters are seen.
    assert!(shown.contains(&"fin".to_string()), "{shown:?}");
    let tab = places(&model, &FixedWidth).tabs[0].area;
    let cursor = painted(&model, model.palette.accent).expect("the cursor");
    let right = tab.x + i32::try_from(tab.width).expect("small");
    assert!(cursor.x >= tab.x && cursor.x + 2 <= right, "{cursor:?}");
}

#[test]
fn a_tab_as_narrow_as_its_icon_draws_no_field() {
    let names = ["a long name"; 14];
    let model = Model {
        renaming: Some(RenamingView {
            tab: 0,
            text: "oculto".into(),
            selected: false,
        }),
        window: (640, 400),
        ..with_tabs(&names, 0)
    };
    assert!(!said(&model).iter().any(|text| text.contains('o')));
}
