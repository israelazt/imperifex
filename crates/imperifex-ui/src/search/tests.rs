use imperifex_domain::i18n::Language;
use imperifex_domain::theme::{palette, Theme};

use super::*;
use crate::testing::FixedWidth;

fn model(view: SearchView) -> Model {
    Model {
        title: String::new(),
        tab_profiles: Vec::new(),
        tabs: Vec::new(),
        active_tab: 0,
        renaming: None,
        menu: None,
        focus: Default::default(),
        settings: None,
        search: Some(view),
        on_link: false,
        language: Language::Spanish,
        palette: palette(Theme::Dark),
        scale: 1.0,
        window: (1000, 640),
        maximized: false,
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

const AREA: Rect = Rect {
    x: 16,
    y: 56,
    width: 968,
    height: 500,
};

fn view(query: &str, found: Option<(usize, usize)>) -> SearchView {
    SearchView {
        query: query.into(),
        found,
    }
}

fn drawn(view: &SearchView) -> DrawList {
    let mut list = DrawList::default();
    let model = model(view.clone());
    draw(
        &model,
        view,
        AREA,
        &Pointer::default(),
        &FixedWidth,
        &mut list,
    );
    list
}

fn said(list: &DrawList) -> Vec<&str> {
    list.floating_texts
        .iter()
        .map(|run| run.text.as_str())
        .collect()
}

#[test]
fn it_is_at_the_top_right_and_all_of_it_floats() {
    let found = places(AREA, 1.0);
    let right = found.all.x + i32::try_from(found.all.width).expect("small");
    assert_eq!((right, found.all.y), (976, 64));
    assert!(found.older.x < found.newer.x && found.newer.x < found.close.x);
    let list = drawn(&view("abc", Some((2, 5))));
    assert!(list.texts.is_empty() && list.rects.is_empty());
}

#[test]
fn it_says_what_is_looked_for_and_which_match_of_how_many() {
    let list = drawn(&view("abc", Some((2, 5))));
    assert!(said(&list).contains(&"abc") && said(&list).contains(&"2/5"));
    let none = drawn(&view("abc", None));
    assert!(said(&none).contains(&"Sin resultados"));
    let empty = drawn(&view("", None));
    assert!(said(&empty).contains(&"Buscar"));
    assert!(!said(&empty).contains(&"Sin resultados"));
}

#[test]
fn of_a_long_search_the_end_is_kept_in_sight() {
    let long = "a".repeat(100) + "final";
    let list = drawn(&view(&long, Some((1, 2))));
    let shown = said(&list).into_iter().find(|s| s.ends_with("final"));
    assert!(shown.is_some_and(|s| s.len() < long.len()));
}

#[test]
fn its_buttons_act_and_a_press_elsewhere_on_it_stays_there() {
    let found = places(AREA, 1.0);
    let press = |area: Rect| {
        let pointer = Pointer {
            position: Some((area.x + 3, area.y + 3)),
            pressed: true,
            ..Pointer::default()
        };
        input(AREA, 1.0, &pointer)
    };
    assert_eq!(press(found.older), Some(Action::SearchOlder));
    assert_eq!(press(found.newer), Some(Action::SearchNewer));
    assert_eq!(press(found.close), Some(Action::CloseSearch));
    assert_eq!(press(found.all), Some(Action::SearchBox));
    let under = Rect {
        y: 300,
        ..found.all
    };
    assert_eq!(press(under), None);
}
