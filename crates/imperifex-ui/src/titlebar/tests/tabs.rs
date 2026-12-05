//! The tabs, the buttons after them and the menu of profiles.

use imperifex_domain::theme::Rgb;
use imperifex_domain::view::{Button as MouseButton, Focus, MenuView, RenamingView};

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
        menu: Some(MenuView::Profiles(vec![
            "Windows PowerShell".into(),
            "WSL".into(),
        ])),
        ..two()
    }
}

fn middle_of(area: Rect) -> (i32, i32) {
    let half = |side: u32| i32::try_from(side / 2).expect("small");
    (area.x + half(area.width), area.y + half(area.height))
}

/// Where the name of the tab at `at` is.
fn on_name(model: &Model, at: usize) -> (i32, i32) {
    let TabPlace { area, close, .. } = places(model, &FixedWidth).tabs[at];
    ((area.x + close.x) / 2, 20)
}

fn on_cross(model: &Model, at: usize) -> (i32, i32) {
    middle_of(places(model, &FixedWidth).tabs[at].close)
}

fn click(model: &Model, (x, y): (i32, i32)) -> Option<Action> {
    asked(model, &released((x, y), x, y))
}

fn press(model: &Model, (x, y): (i32, i32)) -> Option<Action> {
    asked(model, &pressed(x, y))
}

#[test]
fn the_tabs_go_side_by_side_and_the_button_that_opens_another_after_the_last() {
    let found = places(&two(), &FixedWidth);
    let [first, second] = [found.tabs[0].area, found.tabs[1].area];
    // Three letters of 20 and 32 at each side.
    assert_eq!((first.x, first.width, first.height), (284, 124, 48));
    assert_eq!((second.x, second.width), (408, 124));
    let add = found.add.expect("the button");
    assert_eq!((add.x, add.width, add.height), (532, 48, 48));
    assert_eq!((found.more, found.hidden.len()), (None, 0));
}

#[test]
fn when_they_do_not_fit_they_are_squeezed_with_their_names_cut() {
    let names = ["a long name 1", "a long name 2"];
    let model = with_tabs(&names, 0);
    let found = places(&model, &FixedWidth);
    let widths: Vec<u32> = found.tabs.iter().map(|tab| tab.area.width).collect();
    // From 284 to 680: the right piece at 808, less 48 of the piece, 32 of
    // strip and 48 of the button.
    assert_eq!(widths, [198; 2]);
    assert!(found.hidden.is_empty());
    let list = drawn(&model, &Pointer::default());
    let cut = list.texts.iter().filter(|run| run.text.ends_with('…'));
    assert_eq!(cut.count(), 2);
}

#[test]
fn past_the_narrowest_the_rest_are_listed_and_the_one_seen_stays() {
    for window in [640, 1440] {
        for count in [1, 5, 20] {
            for active in [0, count - 1] {
                let names = vec!["a tab"; count];
                let model = Model {
                    window: (window, 600),
                    ..with_tabs(&names, active)
                };
                let found = places(&model, &FixedWidth);
                let case = (window, count, active);
                assert_eq!(found.tabs.len() + found.hidden.len(), count, "{case:?}");
                assert!(found.tabs.iter().any(|tab| tab.tab == active), "{case:?}");
                assert_eq!(found.more.is_some(), !found.hidden.is_empty(), "{case:?}");
                let end = found.end().expect("some") + 48 + 32;
                let right = i32::try_from(window).expect("small") - 192;
                assert!(end <= right, "{case:?} {end}");
                let crowded = found.hidden.len() > 1 && found.tabs.len() > 1;
                let wide = found.tabs.iter().all(|tab| tab.area.width >= 128);
                assert!(!crowded || wide, "{case:?}");
            }
        }
    }
}

#[test]
fn the_button_of_the_rest_says_how_many_and_opens_their_list() {
    let names = ["a name long enough"; 9];
    let model = with_tabs(&names, 0);
    let found = places(&model, &FixedWidth);
    let said = format!("{} más", found.hidden.len());
    let list = drawn(&model, &Pointer::default());
    assert!(list.texts.iter().any(|run| run.text == said), "{said}");
    let more = middle_of(found.more.expect("the button"));
    assert_eq!(click(&model, more), Some(Action::ToggleHiddenTabs));
    let open = Model {
        menu: Some(MenuView::HiddenTabs),
        ..model
    };
    let items = menu_items(&open, &FixedWidth);
    assert_eq!(items.len(), found.hidden.len());
    let chosen = found.hidden[0];
    assert_eq!(
        press(&open, middle_of(items[0])),
        Some(Action::SelectTab(chosen))
    );
    assert_eq!(press(&open, (700, 300)), Some(Action::ToggleHiddenTabs));
    // On its own button the press waits, and letting go closes it.
    assert_eq!(press(&open, more), None);
    assert_eq!(click(&open, more), Some(Action::ToggleHiddenTabs));
}

#[test]
fn the_control_with_the_keyboard_has_a_line_inside_it() {
    let rings = |focus| {
        let model = Model { focus, ..two() };
        let before = drawn(&two(), &Pointer::default()).rects.len();
        drawn(&model, &Pointer::default()).rects.split_off(before)
    };
    assert!(rings(Focus::Terminal).is_empty());
    let found = places(&two(), &FixedWidth);
    for (focus, area) in [
        (Focus::Tab, found.tabs[0].area),
        (Focus::AddTab, found.add.expect("add")),
        (Focus::Close, button_area(Button::Close, 1000, 1.0)),
    ] {
        let lines = rings(focus);
        assert_eq!(lines.len(), 4, "{focus:?}");
        assert_eq!(lines[0].0.x, area.x + 6, "{focus:?}");
    }
}

#[test]
fn the_mouse_resting_on_a_tab_is_told_its_profile() {
    let model = Model {
        tab_profiles: vec!["WSL".into(), "cmd".into()],
        ..two()
    };
    let help = |at: (i32, i32)| {
        let list = drawn(&model, &resting(at.0, at.1));
        list.floating_texts.first().map(|run| run.text.clone())
    };
    assert_eq!(help(on_name(&model, 1)).as_deref(), Some("cmd"));
    assert_eq!(help(on_cross(&model, 1)).as_deref(), Some("Cerrar pestaña"));
    let add = middle_of(places(&model, &FixedWidth).add.expect("add"));
    let said = help(add).expect("said");
    assert!(said.starts_with("Nueva pestaña"), "{said}");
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
fn its_cross_or_the_middle_button_close_a_tab() {
    let model = two();
    let icon = on_cross(&model, 1);
    assert_eq!(press(&model, icon), None, "not until it is let go of");
    assert_eq!(click(&model, icon), Some(Action::CloseTab(1)));
    // Pressed on one place and let go of on another is nothing.
    let (x, y) = on_cross(&model, 0);
    assert_eq!(asked(&model, &released(icon, x, y)), None);
    let (x, y) = on_name(&model, 0);
    let middle = Pointer {
        other: Some((MouseButton::Middle, true)),
        ..at(x, y)
    };
    assert_eq!(asked(&model, &middle), Some(Action::CloseTab(0)));
}

#[test]
fn under_the_mouse_a_tab_shows_the_cross_that_closes_it() {
    let model = two();
    let crosses = |pointer: &Pointer| {
        let list = drawn(&model, pointer);
        let cross = Icon::Close.character().to_string();
        // That of the window's close button is at the right.
        let tabs = list
            .texts
            .iter()
            .filter(|run| run.text == cross && run.x < 856);
        tabs.count()
    };
    assert_eq!(crosses(&Pointer::default()), 0);
    let (x, y) = on_name(&model, 1);
    assert_eq!(crosses(&at(x, y)), 1);
}

#[test]
fn only_the_tab_seen_is_on_the_mint() {
    let model = with_tabs(&["uno", "dos"], 1);
    let list = drawn(&model, &Pointer::default());
    let places = places(&model, &FixedWidth);
    let mint: Vec<Rect> = list
        .rects
        .iter()
        .filter(|(_, colour)| *colour == model.palette.accent)
        .map(|&(area, _)| area)
        .collect();
    assert_eq!(mint, [places.tabs[1].area]);
}

#[test]
fn the_button_after_the_tabs_opens_one_and_with_the_other_button_its_profiles() {
    let model = two();
    let add = middle_of(places(&model, &FixedWidth).add.expect("add"));
    assert_eq!(click(&model, add), Some(Action::NewTab(None)));
    let other = Pointer {
        right_click: true,
        ..at(add.0, add.1)
    };
    assert_eq!(asked(&model, &other), Some(Action::ToggleMenu));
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
    assert!(items[0].y >= 48, "under the bar");
    assert_eq!(
        press(&model, middle_of(items[1])),
        Some(Action::NewTab(Some(1)))
    );
    for elsewhere in [(500, 300), on_name(&model, 1), (700, 20)] {
        let found = press(&model, elsewhere);
        assert_eq!(found, Some(Action::ToggleMenu), "{elsewhere:?}");
    }
    // On its own button, the press waits and letting go opens the usual tab.
    let add = middle_of(places(&model, &FixedWidth).add.expect("add"));
    assert_eq!(press(&model, add), None);
    assert_eq!(click(&model, add), Some(Action::NewTab(None)));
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
fn a_second_press_on_a_tab_asks_to_name_it_and_one_on_its_cross_does_not() {
    let model = two();
    let (x, y) = on_name(&model, 1);
    let again = Pointer {
        double_click: true,
        ..pressed(x, y)
    };
    assert_eq!(asked(&model, &again), Some(Action::RenameTab(1)));
    assert_eq!(press(&model, (x, y)), Some(Action::SelectTab(1)));
    let (x, y) = on_cross(&model, 1);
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
    // Not the tab itself, which is as tall as the bar.
    let found = list
        .rects
        .iter()
        .find(|(area, found)| *found == color && area.height < 48 && area.height > 0);
    found.map(|&(area, _)| area)
}

#[test]
fn the_field_takes_the_names_place() {
    let model = naming("api", true);
    assert!(said(&model).contains(&"api".to_string()));
    assert!(!said(&model).contains(&"uno".to_string()));
    // Selected, it is written the other way round; else the cursor is after it.
    let ink = model.palette.on_accent;
    assert!(painted(&model, ink).expect("behind the name").width > 2);
    let written = naming("api", false);
    let cursor = painted(&written, ink).expect("the cursor");
    assert_eq!(cursor.width, 2);
}

#[test]
fn of_a_long_name_being_written_the_end_is_seen_and_it_stays_in_its_tab() {
    let model = naming("abcdefghijklmnopqrstuvwxyz0123456789-fin", false);
    let shown = said(&model);
    // The tab is as wide as the narrowest, 128: three letters are seen.
    assert!(shown.contains(&"fin".to_string()), "{shown:?}");
    let tab = places(&model, &FixedWidth).tabs[0].area;
    let cursor = painted(&model, model.palette.on_accent).expect("the cursor");
    let right = tab.x + i32::try_from(tab.width).expect("small");
    assert!(cursor.x >= tab.x && cursor.x + 2 <= right, "{cursor:?}");
}

#[test]
fn a_tab_being_named_is_never_too_narrow_to_write_in() {
    let model = naming("x", false);
    let tab = places(&model, &FixedWidth).tabs[0].area;
    assert_eq!(tab.width, 128);
}
