use imperifex_domain::i18n::Language;
use imperifex_domain::theme::{palette, Theme};
use imperifex_domain::view::SettingRow;

use super::*;
use crate::testing::FixedWidth;

fn view() -> SettingsView {
    let row = |label: &str, value: &str| SettingRow {
        label: label.into(),
        value: value.into(),
    };
    SettingsView {
        rows: vec![row("Tema", "Oscuro"), row("Idioma", "English")],
        chosen: 1,
        warning: None,
        version: "Versión 1".into(),
    }
}

fn model() -> Model {
    Model {
        title: String::new(),
        tab_profiles: Vec::new(),
        tabs: Vec::new(),
        active_tab: 0,
        renaming: None,
        menu: None,
        focus: Default::default(),
        settings: Some(view()),
        search: None,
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
    x: 0,
    y: 40,
    width: 1000,
    height: 560,
};

fn middle(area: Rect) -> (i32, i32) {
    let half = |side: u32| i32::try_from(side / 2).expect("small");
    (area.x + half(area.width), area.y + half(area.height))
}

fn press(at: (i32, i32)) -> Option<Action> {
    let pointer = Pointer {
        position: Some(at),
        pressed: true,
        ..Pointer::default()
    };
    input(&view(), AREA, 1.0, &pointer)
}

#[test]
fn the_arrows_and_the_value_of_a_row_change_it() {
    let found = places(&view(), AREA, 1.0);
    let second = found.rows[1];
    let change = |forward| Some(Action::ChangeSetting { row: 1, forward });
    assert_eq!(press(middle(second.back)), change(false));
    assert_eq!(press(middle(second.forward)), change(true));
    assert_eq!(press(middle(second.value)), change(true));
    let (_, y) = middle(second.area);
    assert_eq!(
        press((second.area.x + 20, y)),
        None,
        "its label does nothing"
    );
}

#[test]
fn the_cross_closes_and_moving_over_it_asks_nothing() {
    let found = places(&view(), AREA, 1.0);
    assert_eq!(press(middle(found.close)), Some(Action::CloseSettings));
    let moving = Pointer {
        position: Some(middle(found.close)),
        ..Pointer::default()
    };
    assert_eq!(input(&view(), AREA, 1.0, &moving), None);
}

#[test]
fn it_is_in_the_middle_one_row_under_another_with_the_chosen_one_raised() {
    let found = places(&view(), AREA, 1.0);
    let [first, second] = [found.rows[0].area, found.rows[1].area];
    assert_eq!((first.x, first.width), (180, 640));
    assert_eq!(second.y, first.y + 44);
    let model = model();
    let mut list = DrawList::default();
    draw(
        &model,
        &view(),
        AREA,
        &Pointer::default(),
        &FixedWidth,
        &mut list,
    );
    let raised: Vec<Rect> = list.rounded.iter().map(|shape| shape.area).collect();
    assert_eq!(raised, [second]);
    let said: Vec<&str> = list.texts.iter().map(|run| run.text.as_str()).collect();
    for wanted in [
        "Ajustes",
        "Tema",
        "Oscuro",
        "Idioma",
        "English",
        "Versión 1",
    ] {
        assert!(said.contains(&wanted), "{wanted}: {said:?}");
    }
}

#[test]
fn in_a_small_window_the_rows_get_closer_and_stay_inside() {
    let small = Rect {
        height: 200,
        width: 300,
        ..AREA
    };
    let mut many = view();
    many.rows = vec![many.rows[0].clone(); 8];
    let found = places(&many, small, 1.0);
    for row in &found.rows {
        assert!(row.area.x >= 0 && row.area.width <= 300);
        assert!(row.back.x >= row.area.x);
    }
    assert!(found.rows[0].area.height < 44);
}
