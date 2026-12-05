use imperifex_domain::i18n::Language;
use imperifex_domain::theme::{palette, Theme};
use imperifex_domain::view::{BlockFacts, CommandRow, RanView};

use super::*;
use crate::testing::FixedWidth;

/// A window of 800 by 600 at 100 % with the blocks given.
fn model(blocks: Vec<BlockView>) -> Model {
    Model {
        title: String::new(),
        tab_profiles: Vec::new(),
        tabs: Vec::new(),
        active_tab: 0,
        renaming: None,
        menu: None,
        focus: Default::default(),
        settings: None,
        search: None,
        on_link: false,
        language: Language::Spanish,
        palette: palette(Theme::Dark),
        scale: 1.0,
        window: (800, 600),
        maximized: false,
        focused: true,
        full_screen: false,
        reduced_motion: false,
        high_contrast: false,
        notice: Vec::new(),
        editor: None,
        toast: None,
        blocks,
    }
}

/// A block from 100 to 160 whose command, on its first row, left `free`.
fn block(free: u32, code: i32) -> BlockView {
    BlockView {
        id: 4,
        top: 100,
        height: 60,
        divided: true,
        head: Some(108),
        command: Some(CommandRow {
            y: 100,
            height: 20,
            free,
        }),
        ran: Some(RanView {
            code,
            took: Some("0,1 s".into()),
        }),
        facts: Default::default(),
        selected: false,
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
        ..at(x, y)
    }
}

fn drawn(model: &Model) -> DrawList {
    let mut list = DrawList::default();
    draw_behind(model, 48, &mut list);
    draw_heads(model, &Pointer::default(), &FixedWidth, &mut list);
    list
}

fn said(list: &DrawList) -> Vec<String> {
    list.texts.iter().map(|run| run.text.clone()).collect()
}

fn told(code: i32) -> BlockView {
    BlockView {
        facts: BlockFacts {
            folder: Some("~".into()),
            branch: Some("main".into()),
            at: Some("14:05".into()),
            running: None,
            repeatable: true,
        },
        ..block(700, code)
    }
}

#[test]
fn over_a_command_it_says_where_and_when_it_ran_and_for_how_long() {
    let model = model(vec![told(0)]);
    let found = drawn(&model);
    assert_eq!(said(&found), ["~", "main", "0,1 s", "14:05"]);
    assert_eq!(found.texts[0].color, model.palette.accent_text);
    assert_eq!(found.texts[1].color, model.palette.text_secondary);
    // From 32, with 16 between: the fake font's letters are 16 wide.
    let places: Vec<i32> = found.texts.iter().map(|run| run.x).collect();
    assert_eq!(places, [32, 64, 144, 240]);
    // A command that went well is not pointed out.
    assert!(found.rects.is_empty());
}

#[test]
fn a_failed_one_has_its_mark_and_a_chip_with_the_code() {
    let model = model(vec![told(101)]);
    let found = drawn(&model);
    assert_eq!(said(&found)[4], "Falló, código 101");
    let mark = Rect {
        x: 8,
        y: 108,
        width: 8,
        height: 48,
    };
    assert_eq!(found.rects[0], (mark, model.palette.fail_mark));
    assert_eq!(found.rects[1].1, model.palette.fail_chip);
}

#[test]
fn the_chosen_block_has_its_background_from_side_to_side_and_its_actions() {
    let mut chosen = told(0);
    chosen.selected = true;
    let model = model(vec![chosen]);
    let found = drawn(&model);
    let back = Rect {
        x: 0,
        y: 100,
        width: 800,
        height: 60,
    };
    assert_eq!(found.rects[0], (back, model.palette.selected_block));
    assert_eq!(found.rects[1].1, model.palette.accent);
    let words = said(&found);
    assert_eq!(words[4..], ["Repetir", "Copiar salida"]);
    let press = |x| input(&model, &pressed(x, 130), &FixedWidth);
    // "Repetir" is 144 wide with its padding, and ends at 768.
    assert_eq!(press(700), Some(Action::RepeatBlock(4)));
    assert_eq!(press(500), Some(Action::CopyBlock(4)));
    assert_eq!(press(100), None, "beside them");
}

#[test]
fn a_block_that_is_not_chosen_takes_no_press_and_without_room_says_nothing() {
    let ran = model(vec![told(0)]);
    assert_eq!(input(&ran, &pressed(700, 130), &FixedWidth), None);
    let no_room = model(vec![BlockView {
        head: None,
        ..told(101)
    }]);
    assert_eq!(drawn(&no_room), DrawList::default());
}

#[test]
fn one_that_runs_is_marked_and_says_for_how_long() {
    let mut running = told(0);
    running.ran = None;
    running.facts.running = Some("2,0 s".into());
    let model = model(vec![running]);
    let found = drawn(&model);
    assert!(said(&found).contains(&"2,0 s".to_string()));
    assert_eq!(found.rects[0].1, model.palette.accent);
}
