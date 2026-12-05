use imperifex_domain::i18n::{text, Language, Text};
use imperifex_domain::theme::{palette, Theme};
use imperifex_domain::view::{Action, Pointer};

use super::*;
use crate::testing::FixedWidth;

/// A window of 800 by 600 at 100 %; the fake font's rows are 20 high with
/// letters of 16, and a character is 16 wide.
fn model(view: EditorView) -> Model {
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
        editor: Some(view),
        toast: None,
        blocks: Vec::new(),
    }
}

fn view(command: &str) -> EditorView {
    EditorView {
        prompt: vec!["PS>".into()],
        lines: command.split('\n').map(str::to_string).collect(),
        cursor: (0, command.chars().count()),
        letters: 16,
        ..EditorView::default()
    }
}

fn frame_of(model: &Model) -> crate::Frame {
    crate::frame(model, &Pointer::default(), &FixedWidth)
}

fn run<'a>(list: &'a DrawList, said: &str) -> &'a imperifex_domain::draw::TextRun {
    let found = list.texts.iter().find(|run| run.text == said);
    found.unwrap_or_else(|| panic!("{said:?} is not drawn"))
}

#[test]
fn the_console_keeps_its_size_and_the_output_ends_over_the_editor() {
    let with = frame_of(&model(view("ls")));
    let mut without = model(view("ls"));
    without.editor = None;
    let without = frame_of(&without);
    assert_eq!(with.terminal_area, without.terminal_area);
    assert_eq!(without.output_area, without.terminal_area);
    // From 32 over the bottom, at 568: 16, a row of 20, 8, one of 20 and 16 is
    // 80, and the base gap over it.
    let area = with.output_area;
    assert_eq!((area.y, area.y + area.height as i32), (64, 476));
}

#[test]
fn the_command_goes_after_its_mark_in_a_straight_panel_under_where_the_shell_is() {
    let mut said = view("git");
    said.folder = Some("~".into());
    said.branch = Some("main".into());
    said.changes = Some(2);
    let model = model(said);
    let found = frame_of(&model).draw;
    let palette = model.palette;
    let panel = Rect {
        x: 32,
        y: 488,
        width: 736,
        height: 80,
    };
    assert!(found.rects.contains(&(panel, palette.panel)));
    let folder = run(&found, "~");
    let (branch, changes) = (run(&found, "main"), run(&found, "2 cambios"));
    assert_eq!((folder.x, folder.y), (80, 504));
    assert_eq!(folder.color, palette.accent_text);
    assert_eq!(branch.color, palette.text_secondary);
    assert_eq!((branch.x, changes.x), (112, 192));
    let (mark, command) = (run(&found, &MARK.to_string()), run(&found, "git"));
    assert_eq!((mark.x, command.x, command.y), (80, 112, 532));
    assert_eq!(mark.color, palette.accent_text);
    assert_eq!(
        (command.font, command.size),
        (UiFont::Mono { bold: true }, 16)
    );
    // The prompt of the shell is not written.
    assert!(found.texts.iter().all(|run| run.text != "PS>"));
}

#[test]
fn a_shell_that_has_not_said_where_it_is_still_shows_its_prompt() {
    let mut one = view("a");
    one.changes = Some(1);
    let found = frame_of(&model(one)).draw;
    assert_eq!(run(&found, "PS>").x, 80);
    run(&found, "1 cambio");
}

#[test]
fn the_cursor_is_a_bar_after_what_is_before_it_and_the_suggestion_starts_there() {
    let mut typed = view("git");
    typed.suggestion = " push".into();
    let model = model(typed);
    let found = frame_of(&model).draw;
    let bar = found.rounded.last().expect("the cursor");
    let command = run(&found, "git");
    assert_eq!((bar.area.x, bar.area.y), (112 + 48, command.y));
    assert_eq!((bar.area.width, bar.area.height, bar.radius), (2, 20, 0));
    let grey = run(&found, " push");
    assert_eq!((grey.x, grey.y), (bar.area.x, command.y));
    assert_eq!(grey.color, model.palette.text_secondary);
}

#[test]
fn without_the_keyboard_there_is_no_cursor() {
    let mut unfocused = model(view("x"));
    unfocused.focused = false;
    assert!(frame_of(&unfocused).draw.rounded.is_empty());
}

#[test]
fn what_tab_would_write_is_said_at_the_right_unless_the_command_reaches_there() {
    let mut near = view("cd s");
    near.completion = Some("source".into());
    let words = "Tab completa: source";
    let model_near = model(near.clone());
    let found = frame_of(&model_near).draw;
    let said = run(&found, words);
    // Against 32 from the right of the panel, with letters 16 wide.
    assert_eq!(said.x + 16 * words.chars().count() as i32, 736);
    assert_eq!(said.color, model_near.palette.text_secondary);
    near.lines = vec!["x".repeat(30)];
    near.cursor = (0, 30);
    let found = frame_of(&model(near)).draw;
    assert!(found.texts.iter().all(|run| run.text != words));
}

#[test]
fn a_line_more_makes_the_panel_a_row_taller() {
    let one = frame_of(&model(view("a"))).output_area.height;
    let two = frame_of(&model(view(
        "a
b",
    )))
    .output_area
    .height;
    assert_eq!(one - two, 20);
}

#[test]
fn why_a_command_was_not_sent_is_said_in_the_row_over_it() {
    let mut refused = view(
        "a
b",
    );
    refused.refused = true;
    let model = model(refused);
    let found = frame_of(&model).draw;
    let why = run(&found, text(Language::Spanish, Text::EditorRefused));
    assert_eq!(why.color, model.palette.warning);
}

#[test]
fn a_press_in_the_box_asks_for_the_cursor_at_the_closest_place_of_the_text() {
    let model = model(view("hola\nmundo"));
    let draw = frame_of(&model).draw;
    let second = run(&draw, "mundo");
    let press = |x, y| {
        let pointer = Pointer {
            position: Some((x, y)),
            pressed: true,
            held_from: Some((x, y)),
            ..Pointer::default()
        };
        crate::frame(&model, &pointer, &FixedWidth).actions
    };
    let place = |line, column| vec![Action::PlaceCursor { line, column }];
    // Letters are 16 wide: past the middle of the second is after it.
    assert_eq!(press(second.x + 25, second.y + 5), place(1, 2));
    assert_eq!(press(second.x + 600, second.y + 5), place(1, 5));
    // On the row over the command it is the first one.
    assert_eq!(press(second.x, second.y - 40), place(0, 0));
    let above = press(400, 100);
    assert!(
        matches!(above[..], [Action::Output(_)]),
        "the output is not the box"
    );
}

#[test]
fn strings_and_parameters_are_set_apart() {
    let model = model(view("a -b 'c'"));
    let found = frame_of(&model).draw;
    let palette = model.palette;
    let (plain, parameter) = (run(&found, "a "), run(&found, "-b"));
    assert_eq!((plain.x, parameter.x), (112, 144));
    assert_eq!(plain.color, palette.text);
    assert_eq!(parameter.color, palette.text_secondary);
    assert_eq!(run(&found, "'c'").color, palette.accent_text);
}
