//! Looking for a text in the output, history included (T3.6): capitals do not
//! matter, and a line that did not fit in a row is looked at whole.

use crate::grid::Grid;
use crate::line_text::{line_at, stretch_of};
use crate::selection::Stretch;

/// With more matches than this, only the newest are kept: nobody reads so many.
const MOST: usize = 10_000;

/// A character as it is compared. One whose small form is several characters
/// takes the first: each stays in its own place.
fn folded(character: char) -> char {
    character.to_lowercase().next().unwrap_or(character)
}

/// Where `query` is in the history and the screen, from the oldest of those
/// kept. Matches do not overlap.
pub fn find(screen: &Grid, query: &str) -> Vec<Stretch> {
    let wanted: Vec<char> = query.chars().map(folded).collect();
    let mut found = Vec::new();
    if wanted.is_empty() {
        return found;
    }
    let mut index = 0;
    while index < screen.lines() {
        let (characters, last) = line_at(screen, index);
        let said: Vec<char> = characters.iter().map(|c| folded(c.character)).collect();
        let mut from = 0;
        while from + wanted.len() <= said.len() {
            if said[from..from + wanted.len()] == wanted[..] {
                found.extend(stretch_of(&characters, from, from + wanted.len()));
                from += wanted.len();
            } else {
                from += 1;
            }
        }
        index = last + 1;
        // Now and then, not on every one: dropping from the front moves all.
        if found.len() > MOST * 2 {
            found.drain(..found.len() - MOST);
        }
    }
    found.drain(..found.len().saturating_sub(MOST));
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interpret::apply;
    use crate::selection::text;
    use crate::sequence::Sequence;
    use crate::terminal::Terminal;

    fn screen(columns: u16, rows: u16, lines: &[&str]) -> Terminal {
        let mut terminal = Terminal::new(columns, rows);
        for (at, line) in lines.iter().enumerate() {
            if at > 0 {
                apply(&mut terminal, Sequence::Control(b'\r'));
                apply(&mut terminal, Sequence::Control(b'\n'));
            }
            for character in line.chars() {
                apply(&mut terminal, Sequence::Print(character));
            }
        }
        terminal
    }

    fn said(terminal: &Terminal, query: &str) -> Vec<String> {
        let screen = terminal.screen();
        let found = find(screen, query);
        found.iter().map(|&one| text(screen, one)).collect()
    }

    #[test]
    fn every_match_is_found_from_the_oldest_in_history_and_screen() {
        let found = screen(20, 2, &["uno ERROR", "dos", "error tres error"]);
        assert!(found.screen().history_len() > 0);
        assert_eq!(said(&found, "Error"), ["ERROR", "error", "error"]);
        let names: Vec<i64> = find(found.screen(), "error")
            .iter()
            .map(|one| one.from.0)
            .collect();
        assert!(names[0] < names[1], "{names:?}");
    }

    #[test]
    fn a_match_cut_by_the_end_of_a_row_is_one() {
        let found = screen(6, 4, &["abcdefghij"]);
        assert_eq!(said(&found, "efgh"), ["efgh"]);
        let one = find(found.screen(), "efgh")[0];
        assert_eq!((one.from.1, one.to.1), (4, 2));
        assert_ne!(one.from.0, one.to.0);
    }

    #[test]
    fn wide_characters_and_accents_take_their_cells() {
        let found = screen(20, 2, &["a界b ñandú"]);
        let one = find(found.screen(), "界b")[0];
        assert_eq!((one.from.1, one.to.1), (1, 4));
        assert_eq!(said(&found, "ÑANDÚ"), ["ñandú"]);
    }

    #[test]
    fn with_too_many_matches_the_newest_are_the_ones_kept() {
        let lines = vec!["aaaaaaaaaa"; 2500];
        let found = screen(12, 3, &lines);
        let all = find(found.screen(), "a");
        assert_eq!(all.len(), MOST);
        let newest = found.screen().history_added() + 2;
        let last = all.last().expect("some").from;
        assert_eq!(last, (i64::try_from(newest).expect("small"), 9));
    }

    #[test]
    fn matches_do_not_overlap_and_nothing_is_found_for_nothing() {
        let found = screen(10, 2, &["aaaa"]);
        assert_eq!(said(&found, "aa"), ["aa", "aa"]);
        assert!(find(found.screen(), "").is_empty());
        assert!(find(found.screen(), "b").is_empty());
    }
}
