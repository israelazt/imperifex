//! Selecting text of the output with the mouse: by characters, by words or by
//! whole lines, across the screen and its history.
//!
//! A line is named by the number of rows the history had been given before it:
//! it keeps that name while output pushes it up. A change of size counts again,
//! so what was selected is let go of then.

use crate::grid::{Cell, Grid, Span};

/// What a double click does not take as part of a word, besides spaces. Paths
/// and addresses are one word.
const DELIMITERS: &str = "\"'`()[]{}<>|;,";

/// A place in the text: a cell, and which half of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spot {
    pub line: i64,
    pub column: usize,
    pub right_half: bool,
}

/// What a drag takes at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Unit {
    #[default]
    Cells,
    Words,
    Lines,
}

/// From a place between two cells to a later one: a line and how many of its
/// cells are before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stretch {
    pub from: (i64, usize),
    pub to: (i64, usize),
}

impl Stretch {
    /// The columns of `line` that are in it, up to, not including, the last, of
    /// a screen `width` wide.
    pub fn columns_on(self, line: i64, width: usize) -> Option<(usize, usize)> {
        if line < self.from.0 || line > self.to.0 {
            return None;
        }
        let from = if line == self.from.0 { self.from.1 } else { 0 };
        let to = if line == self.to.0 { self.to.1 } else { width };
        let to = to.min(width);
        (from < to).then_some((from, to))
    }

    /// The same, with its lines counted from `line`.
    pub fn counted_from(self, line: i64) -> Self {
        Self {
            from: (self.from.0 - line, self.from.1),
            to: (self.to.0 - line, self.to.1),
        }
    }

    fn joined(self, other: Self) -> Self {
        Self {
            from: self.from.min(other.from),
            to: self.to.max(other.to),
        }
    }
}

/// What is being selected, or was: from where the mouse went down to where it
/// is or went up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    anchor: Spot,
    head: Spot,
    unit: Unit,
}

impl Selection {
    pub fn new(at: Spot, unit: Unit) -> Self {
        Self {
            anchor: at,
            head: at,
            unit,
        }
    }

    /// Takes it as far as `to`.
    pub fn reach(&mut self, to: Spot) {
        self.head = to;
    }

    /// What it takes of the text of `screen`; `None` if nothing.
    pub fn stretch(&self, screen: &Grid) -> Option<Stretch> {
        let ends = [self.anchor, self.head];
        let [a, b] = match self.unit {
            Unit::Cells => ends.map(|spot| {
                let at = (spot.line, spot.column + usize::from(spot.right_half));
                Stretch { from: at, to: at }
            }),
            Unit::Words => ends.map(|spot| word(screen, spot)),
            Unit::Lines => ends.map(|spot| whole_line(screen, spot)),
        };
        let found = a.joined(b);
        (found.from < found.to).then_some(found)
    }
}

/// The name of the oldest line `screen` keeps.
fn first_line(screen: &Grid) -> i64 {
    let before = screen
        .history_added()
        .saturating_sub(screen.history_len() as u64);
    i64::try_from(before).unwrap_or(i64::MAX)
}

/// Which line of those kept is the one named `line`, if it is still one.
pub(crate) fn kept(screen: &Grid, line: i64) -> Option<usize> {
    let index = usize::try_from(line.checked_sub(first_line(screen))?).ok()?;
    (index < screen.lines()).then_some(index)
}

pub(crate) fn named(screen: &Grid, index: usize) -> i64 {
    first_line(screen).saturating_add(i64::try_from(index).unwrap_or(i64::MAX))
}

/// The first and the last of the lines that `index` is a part of: what did not
/// fit in a row goes on in the next.
pub(crate) fn whole(screen: &Grid, index: usize) -> (usize, usize) {
    let mut first = index;
    while first > 0 && screen.goes_on(first - 1) {
        first -= 1;
    }
    let mut last = index;
    while last + 1 < screen.lines() && screen.goes_on(last) {
        last += 1;
    }
    (first, last)
}

fn whole_line(screen: &Grid, at: Spot) -> Stretch {
    let (first, last) = match kept(screen, at.line) {
        Some(index) => {
            let (first, last) = whole(screen, index);
            (named(screen, first), named(screen, last))
        }
        None => (at.line, at.line),
    };
    Stretch {
        from: (first, 0),
        to: (last, screen.columns()),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Space,
    Delimiter,
    Letter,
}

fn kind(character: char) -> Kind {
    // The lines and blocks that programs draw their boxes with.
    let drawn = matches!(character, '\u{2500}'..='\u{259F}');
    if character.is_whitespace() {
        Kind::Space
    } else if drawn || DELIMITERS.contains(character) {
        Kind::Delimiter
    } else {
        Kind::Letter
    }
}

/// What each column of the line `index` is; a wide character is the same in
/// both of its columns.
fn kinds(screen: &Grid, index: usize) -> Vec<Kind> {
    let mut found = Vec::with_capacity(screen.columns());
    for cell in screen.line_cells(index) {
        let same = (cell.span() == Span::Continuation)
            .then(|| found.last().copied())
            .flatten();
        found.push(same.unwrap_or_else(|| kind(cell.base())));
    }
    found.resize(screen.columns(), Kind::Space);
    found
}

/// The word under `at`: a run of letters or of spaces, or one delimiter.
fn word(screen: &Grid, at: Spot) -> Stretch {
    let width = screen.columns();
    let column = at.column.min(width.saturating_sub(1));
    let alone = Stretch {
        from: (at.line, column),
        to: (at.line, column + 1),
    };
    let Some(index) = kept(screen, at.line) else {
        return alone;
    };
    let (first, last) = whole(screen, index);
    let all: Vec<Kind> = (first..=last)
        .flat_map(|line| kinds(screen, line))
        .collect();
    let here = (index - first) * width + column;
    let Some(&found) = all.get(here) else {
        return alone;
    };
    if found == Kind::Delimiter {
        return alone;
    }
    let before = all[..here].iter().rev().take_while(|&&k| k == found);
    let from = here - before.count();
    let to = here + all[here..].iter().take_while(|&&k| k == found).count();
    let place = |at: usize| (named(screen, first + at / width), at % width);
    // The end goes after its last column, on that column's line.
    let end = place(to - 1);
    Stretch {
        from: place(from),
        to: (end.0, end.1 + 1),
    }
}

/// The text of `stretch`, as it was written: what did not fit in a row is
/// joined again, and the spaces at the end of a line are not part of it.
pub fn text(screen: &Grid, stretch: Stretch) -> String {
    let mut text = String::new();
    for line in stretch.from.0..=stretch.to.0 {
        let Some(index) = kept(screen, line) else {
            continue;
        };
        let cells = screen.line_cells(index);
        let (from, to) = stretch
            .columns_on(line, screen.columns())
            .unwrap_or_default();
        let row = cut(&cells, from, to);
        let goes_on = screen.goes_on(index);
        if to >= cells.len() && !goes_on {
            text.push_str(row.trim_end_matches(' '));
        } else {
            text.push_str(&row);
        }
        if line < stretch.to.0 && !goes_on {
            text.push('\n');
        }
    }
    text
}

/// What the cells from `from` up to `to` show. Half a wide character takes it
/// whole.
fn cut(cells: &[Cell], from: usize, to: usize) -> String {
    let to = to.min(cells.len());
    let mut from = from.min(to);
    if from < to && cells[from].span() == Span::Continuation {
        from = from.saturating_sub(1);
    }
    let mut row = String::new();
    for cell in &cells[from..to] {
        cell.push_to(&mut row);
    }
    row
}

#[cfg(test)]
mod tests;
