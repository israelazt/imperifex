//! A line of the output as it was written, with what did not fit in a row joined
//! again, and where each of its characters is. What looks for something in the
//! text, a word or a link, looks here.

use crate::grid::{Grid, Span};
use crate::selection::{named, whole, Stretch};

/// A character of a line and the cells it is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed {
    pub character: char,
    /// The line of the grid, by its name (see [`crate::selection`]).
    pub line: i64,
    pub column: usize,
    /// How many cells it takes; none for a mark over the one before.
    pub width: usize,
}

/// The characters of the whole line that the line `index` of `screen` is part
/// of, and the index of its last row.
pub fn line_at(screen: &Grid, index: usize) -> (Vec<Placed>, usize) {
    let (first, last) = whole(screen, index);
    let mut found = Vec::new();
    for at in first..=last {
        let line = named(screen, at);
        for (column, cell) in screen.line_cells(at).into_iter().enumerate() {
            if cell.span() == Span::Continuation {
                continue;
            }
            let width = if cell.span() == Span::Double { 2 } else { 1 };
            found.push(Placed {
                character: cell.base(),
                line,
                column,
                width,
            });
            found.extend(cell.marks().chars().map(|character| Placed {
                character,
                line,
                column,
                width: 0,
            }));
        }
    }
    (found, last)
}

/// What the characters from `from` up to, not including, `to` take.
pub fn stretch_of(characters: &[Placed], from: usize, to: usize) -> Option<Stretch> {
    let first = characters.get(from)?;
    let last = characters.get(to.checked_sub(1)?)?;
    Some(Stretch {
        from: (first.line, first.column),
        to: (last.line, last.column + last.width.max(1)),
    })
}
