//! Joining the rows of each line and cutting it again at a new width. Rows go
//! in one at a time and come out packed, so a long history is never held as
//! cells all at once.

use super::history::{History, Line};
use super::row::{Row, Wrap};
use super::{Cell, Mark, Position, Span};

pub(super) struct Rewrap {
    columns: usize,
    rows: usize,
    /// The cut rows, the oldest first: the history and then the screen.
    out: History,
    /// How many rows were cut, the forgotten ones included.
    made: usize,
    /// The cells of the line being joined.
    line: Vec<Cell>,
    /// What starts on it: it goes to the first of its new rows.
    mark: Option<Mark>,
    /// How many of the rows cut, counted as `made`, are of the history: they
    /// do not come down to the screen.
    kept_above: usize,
    /// Where the cursor is in `line`, if it is on this line.
    pending: Option<usize>,
    /// The cursor's row, counted as `made`, and its column.
    cursor: Option<(usize, usize)>,
}

/// A row cut before a wide character keeps its empty last cell, as one that
/// was written does: joining takes exactly that cell out.
fn pack_cut(cells: &[Cell], wrap: Wrap) -> Line {
    if wrap == Wrap::BeforeWide {
        let mut row = cells.to_vec();
        row.push(Cell::default());
        Line::pack(&row, wrap)
    } else {
        Line::pack(cells, wrap)
    }
}

/// The screen and history after cutting again.
pub(super) struct Done {
    pub history: History,
    pub screen: Vec<Row>,
    pub cursor: Position,
    pub wrap_pending: bool,
}

impl Rewrap {
    pub fn new(columns: usize, rows: usize, history_limit: usize) -> Self {
        Self {
            columns,
            rows,
            out: History::new(history_limit + rows),
            made: 0,
            kept_above: 0,
            line: Vec::new(),
            mark: None,
            pending: None,
            cursor: None,
        }
    }

    /// All of the history went in: what follows is of the screen. A line that
    /// goes on from one into the other stays cut there: the console's screen
    /// starts in its middle, and it paints that row with the rest of it alone.
    pub fn history_ends(&mut self) {
        if !self.line.is_empty() {
            self.cut(Wrap::GoesOn);
        }
        self.kept_above = self.made;
    }

    /// Takes the next old row; `cursor` is its column if the cursor is there.
    pub fn row(
        &mut self,
        (cells, wrap, mark): (Vec<Cell>, Wrap, Option<Mark>),
        cursor: Option<usize>,
    ) {
        self.mark = self.mark.or(mark);
        if let Some(column) = cursor {
            self.pending = Some(self.line.len() + column);
        }
        self.line.extend(cells);
        match wrap {
            Wrap::End => self.cut(Wrap::End),
            Wrap::GoesOn => {}
            Wrap::BeforeWide => {
                self.line.pop();
            }
        }
    }

    /// Cuts what was joined into rows of the new width. `after` is how the
    /// last one ends: with its line, or going on in rows still to come.
    fn cut(&mut self, after: Wrap) {
        let mut line = std::mem::take(&mut self.line);
        let cursor = self.pending.take();
        let empty = Cell::default();
        let written = line
            .iter()
            .rposition(|cell| *cell != empty)
            .map_or(0, |at| at + 1);
        // The line keeps reaching the cursor, though nothing is written there.
        // One that goes on keeps the spaces at its end: they are inside it.
        if after == Wrap::End {
            line.resize(written.max(cursor.unwrap_or(0)), empty);
        }
        let mut from = 0;
        loop {
            let (to, wrap) = self.end_of_row(&line, from);
            if to == from && wrap != Wrap::End {
                // Two columns do not fit in a screen of one: it is dropped.
                from += 2;
                continue;
            }
            self.note_cursor(cursor, from, to, wrap == Wrap::End);
            let last = wrap == Wrap::End;
            let mut cut = pack_cut(&line[from..to], if last { after } else { wrap });
            cut.mark = self.mark.take();
            self.out.push(cut);
            self.made += 1;
            if last {
                return;
            }
            from = to;
        }
    }

    /// Where the row that starts at `from` ends, and whether the line goes on.
    fn end_of_row(&self, line: &[Cell], from: usize) -> (usize, Wrap) {
        let to = from + self.columns;
        if to >= line.len() {
            (line.len().max(from), Wrap::End)
        } else if line[to].span() == Span::Continuation {
            (to - 1, Wrap::BeforeWide)
        } else {
            (to, Wrap::GoesOn)
        }
    }

    fn note_cursor(&mut self, cursor: Option<usize>, from: usize, to: usize, last: bool) {
        if let Some(at) = cursor {
            if at >= from && (at < to || last) {
                self.cursor = Some((self.made, at - from));
            }
        }
    }

    /// The last rows are the screen, and the cursor's row is one of them. What
    /// was in the history stays there, even with the screen not full: the
    /// console keeps no history, and paints those rows as empty.
    pub fn finish(mut self) -> Done {
        if !self.line.is_empty() || self.pending.is_some() {
            self.cut(Wrap::End);
        }
        let held = self.out.len();
        let forgotten = self.made - held;
        let (cursor_row, column) = self.cursor.unwrap_or((forgotten, 0));
        let cursor_row = cursor_row.saturating_sub(forgotten);
        let kept_above = self.kept_above.saturating_sub(forgotten);
        let start = held
            .saturating_sub(self.rows)
            .max(kept_above)
            .min(cursor_row);
        let limit = self.out.limit() - self.rows;
        let mut history = History::new(limit);
        for _ in 0..start {
            if let Some(line) = self.out.pop_oldest() {
                history.push(line);
            }
        }
        let mut screen = Vec::with_capacity(self.rows);
        while screen.len() < self.rows {
            let line = self.out.pop_oldest();
            screen.push(self.unpack(line));
        }
        Done {
            history,
            screen,
            cursor: Position {
                row: cursor_row - start,
                column: column.min(self.columns - 1),
            },
            // The cursor just past a full row waits there for the next one.
            wrap_pending: column == self.columns,
        }
    }

    fn unpack(&self, line: Option<Line>) -> Row {
        let blank = Cell::default();
        let Some(line) = line else {
            return Row::empty(self.columns, &blank);
        };
        let mut cells = line.cells();
        cells.resize(self.columns, blank);
        Row {
            cells,
            mark: line.mark,
            wrap: line.wrap,
        }
    }
}
