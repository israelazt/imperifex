use super::*;
use crate::interpret::apply;
use crate::sequence::Sequence;
use crate::terminal::Terminal;

/// A screen of `columns` by 4 that was written `text`, with `\n` as the end of
/// a line.
fn screen(columns: u16, text: &str) -> Terminal {
    let mut terminal = Terminal::new(columns, 4);
    write(&mut terminal, text);
    terminal
}

fn write(terminal: &mut Terminal, text: &str) {
    for character in text.chars() {
        let sequence = match character {
            '\n' => {
                apply(terminal, Sequence::Control(b'\r'));
                Sequence::Control(b'\n')
            }
            other => Sequence::Print(other),
        };
        apply(terminal, sequence);
    }
}

fn left(line: i64, column: usize) -> Spot {
    Spot {
        line,
        column,
        right_half: false,
    }
}

fn right(line: i64, column: usize) -> Spot {
    Spot {
        right_half: true,
        ..left(line, column)
    }
}

/// What is taken by dragging from `from` to `to`.
fn dragged(terminal: &Terminal, from: Spot, to: Spot, unit: Unit) -> Option<String> {
    let mut selection = Selection::new(from, unit);
    selection.reach(to);
    let stretch = selection.stretch(terminal.screen())?;
    Some(text(terminal.screen(), stretch))
}

fn double_click(terminal: &Terminal, at: Spot) -> String {
    dragged(terminal, at, at, Unit::Words).expect("a word")
}

#[test]
fn a_cell_is_taken_once_the_mouse_passes_its_middle_either_way() {
    let found = screen(10, "abcdef");
    let take = |from, to| dragged(&found, from, to, Unit::Cells);
    assert_eq!(take(left(0, 1), left(0, 1)), None);
    assert_eq!(take(left(0, 1), right(0, 0)), None);
    assert_eq!(take(left(0, 1), right(0, 3)).as_deref(), Some("bcd"));
    assert_eq!(take(right(0, 3), left(0, 1)).as_deref(), Some("bcd"));
    assert_eq!(take(left(0, 1), left(0, 3)).as_deref(), Some("bc"));
}

#[test]
fn several_lines_lose_the_spaces_at_their_ends_but_not_the_ones_chosen_within() {
    let found = screen(10, "ab cd\nef\ngh");
    let take = |from, to| dragged(&found, from, to, Unit::Cells).expect("a text");
    assert_eq!(take(left(0, 3), right(2, 0)), "cd\nef\ng");
    // To the middle of the line: its space is part of what was chosen.
    assert_eq!(take(left(0, 0), left(0, 3)), "ab ");
}

#[test]
fn a_line_that_did_not_fit_is_joined_again() {
    let found = screen(4, "abcdefg\nh");
    let take = dragged(&found, left(0, 0), right(2, 3), Unit::Cells);
    assert_eq!(take.as_deref(), Some("abcdefg\nh"));
}

#[test]
fn a_double_click_takes_a_word_a_path_whole_and_a_delimiter_alone() {
    let found = screen(30, r#"cd C:\a-b\c.txt ("x y")"#);
    assert_eq!(double_click(&found, left(0, 0)), "cd");
    assert_eq!(double_click(&found, right(0, 8)), r"C:\a-b\c.txt");
    assert_eq!(double_click(&found, left(0, 16)), "(");
    assert_eq!(double_click(&found, left(0, 18)), "x");
}

#[test]
fn a_word_cut_by_the_end_of_a_row_is_taken_whole() {
    let found = screen(4, "ab cdefg h");
    for at in [left(0, 3), left(1, 0), left(1, 3)] {
        assert_eq!(double_click(&found, at), "cdefg", "{at:?}");
    }
}

#[test]
fn dragging_by_words_or_lines_takes_whole_ones_at_both_ends() {
    let found = screen(20, "one two three\nfour");
    let words = dragged(&found, left(0, 5), left(0, 1), Unit::Words);
    assert_eq!(words.as_deref(), Some("one two"));
    let lines = dragged(&found, left(1, 1), left(0, 6), Unit::Lines);
    assert_eq!(lines.as_deref(), Some("one two three\nfour"));
}

#[test]
fn half_a_wide_character_takes_it_whole() {
    let found = screen(10, "a界b");
    let take = dragged(&found, left(0, 2), right(0, 3), Unit::Cells);
    assert_eq!(take.as_deref(), Some("界b"));
    assert_eq!(double_click(&found, left(0, 2)), "a界b");
}

#[test]
fn what_was_selected_keeps_its_name_while_output_pushes_it_into_the_history() {
    let mut found = screen(10, "uno\ndos\ntres\ncuatro");
    let mut selection = Selection::new(left(0, 0), Unit::Lines);
    selection.reach(left(1, 0));
    let stretch = selection.stretch(found.screen()).expect("a stretch");
    write(&mut found, "\ncinco\nseis\nsiete");
    assert!(found.screen().history_len() >= 3);
    assert_eq!(text(found.screen(), stretch), "uno\ndos");
}

#[test]
fn each_line_says_which_of_its_columns_are_in_it() {
    let stretch = Stretch {
        from: (2, 3),
        to: (4, 5),
    };
    let found: Vec<_> = (1..6).map(|line| stretch.columns_on(line, 10)).collect();
    let expected = [None, Some((3, 10)), Some((0, 10)), Some((0, 5)), None];
    assert_eq!(found, expected);
    assert_eq!(stretch.counted_from(2).from, (0, 3));
}
