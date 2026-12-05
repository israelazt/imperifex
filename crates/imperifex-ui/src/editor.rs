//! The command editor at the foot of the output (T-D22), from the guide's 6.3:
//! a panel with a row that says where the shell is, and under it the command
//! after a mark, with what `Tab` would write at its right.

use imperifex_domain::draw::{DrawList, Rect, Rounded, UiFont};
use imperifex_domain::editor::highlight::{self, Kind};
use imperifex_domain::i18n::{fill, Text};
use imperifex_domain::ports::TextMeasure;
use imperifex_domain::scale::Space;
use imperifex_domain::type_style::TextStyle;
use imperifex_domain::view::{EditorView, Model};

use crate::metrics;
use crate::parts::piece;
use crate::text::Ink;

mod context;
mod wrap;

/// What goes before the command.
const MARK: char = '\u{203a}';
/// The font of the mark and the command.
const COMMAND: UiFont = UiFont::Mono { bold: true };

fn signed(pixels: u32) -> i32 {
    i32::try_from(pixels).unwrap_or(i32::MAX)
}

fn count(rows: usize) -> u32 {
    u32::try_from(rows).unwrap_or(u32::MAX)
}

/// Where the parts of the editor are, against `bottom`.
struct Layout {
    command: wrap::Command,
    /// The panel.
    area: Rect,
    /// A row of the command, and its width of a character.
    line: u32,
    one: u32,
    /// The row that says where the shell is.
    context: Rect,
    /// Where the first row of the command is.
    left: i32,
    first_row: i32,
}

fn layout(model: &Model, view: &EditorView, bottom: i32, measure: &dyn TextMeasure) -> Layout {
    let scale = model.scale;
    let (half, rem, side) = (
        Space::Half.px(scale),
        Space::One.px(scale),
        Space::Two.px(scale),
    );
    let inside_left = Space::Three.px(scale);
    let width = model.window.0.saturating_sub(side * 2);
    // Every character of a font of the output is as wide as this one.
    let one = measure
        .width(&'0'.to_string(), COMMAND, view.letters)
        .max(1);
    let mark = one * 2;
    let room = width.saturating_sub(inside_left + side + mark);
    let command = wrap::command(view, usize::try_from(room / one).unwrap_or(1).max(1));
    let line = measure.line_height(COMMAND, view.letters);
    let meta = TextStyle::Meta;
    let said = measure.line_height(meta.font(), meta.px(scale));
    let height = rem + said + half + count(command.rows.len()) * line + rem;
    let area = Rect {
        x: signed(side),
        y: bottom.saturating_sub(signed(height)),
        width,
        height,
    };
    let context = Rect {
        x: area.x.saturating_add(signed(inside_left)),
        y: area.y.saturating_add(signed(rem)),
        width: width.saturating_sub(inside_left + side),
        height: said,
    };
    Layout {
        left: context.x.saturating_add(signed(mark)),
        first_row: context.y.saturating_add(signed(said + half)),
        command,
        area,
        line,
        one,
        context,
    }
}

/// The place of the text under the point `at`, if it is in the box: its line
/// and how many characters of it are before, the closest there is.
pub fn place_at(
    model: &Model,
    view: &EditorView,
    bottom: i32,
    (x, y): (i32, i32),
    measure: &dyn TextMeasure,
) -> Option<(usize, usize)> {
    let layout = layout(model, view, bottom, measure);
    let end = layout.area.y.saturating_add(signed(layout.area.height));
    if y < layout.area.y || y >= end || x < layout.area.x {
        return None;
    }
    let line = layout.line.max(1);
    let down = u32::try_from(y.saturating_sub(layout.first_row)).unwrap_or(0) / line;
    let last = layout.command.rows.len().checked_sub(1)?;
    let row = usize::try_from(down).unwrap_or(last).min(last);
    let text = &layout.command.rows[row];
    let one = layout.one;
    // Past the middle of a letter is after it.
    let along = u32::try_from(x.saturating_sub(layout.left)).unwrap_or(0) + one / 2;
    let column = usize::try_from(along / one).unwrap_or(0);
    let (of_line, before) = *layout.command.starts.get(row)?;
    Some((of_line, before + column.min(text.chars().count())))
}

/// Draws the editor against `bottom`, as tall as what it holds, and says where
/// its top is: the output ends over it.
pub fn draw(
    model: &Model,
    view: &EditorView,
    bottom: i32,
    measure: &dyn TextMeasure,
    into: &mut DrawList,
) -> i32 {
    let layout = layout(model, view, bottom, measure);
    piece(layout.area, model.palette.panel, into);
    context::draw(model, view, layout.context, measure, into);
    let mark = Ink {
        font: COMMAND,
        size: view.letters,
        color: model.palette.accent_text,
    };
    let at = (layout.context.x, layout.first_row);
    into.texts.push(mark.run(at, MARK.to_string()));
    let written = Written {
        left: layout.left,
        top: layout.first_row,
        line: layout.line,
    };
    written.draw(model, view, &layout.command, measure, into);
    let end = layout
        .context
        .x
        .saturating_add(signed(layout.context.width));
    written.say_completion(model, view, &layout.command, end, measure, into);
    layout.area.y
}

/// Where the rows of the command are.
struct Written {
    left: i32,
    top: i32,
    line: u32,
}

impl Written {
    fn row_top(&self, row: usize) -> i32 {
        self.top.saturating_add(signed(count(row) * self.line))
    }

    /// The rows of the command, with what is set apart in its colour.
    fn rows(
        &self,
        model: &Model,
        view: &EditorView,
        command: &wrap::Command,
        measure: &dyn TextMeasure,
        into: &mut DrawList,
    ) {
        let ink = |color| Ink {
            font: COMMAND,
            size: view.letters,
            color,
        };
        let kinds = highlight::kinds(&view.lines);
        for (at, row) in command.rows.iter().enumerate() {
            let (line, before) = command.starts[at];
            let of_row = kinds.get(line).map(|kinds| kinds.get(before..));
            let mut kinds = of_row.flatten().unwrap_or_default().iter().copied();
            let mut x = self.left;
            let mut rest = row.chars().peekable();
            while rest.peek().is_some() {
                // The characters from here that are of one kind.
                let kind = kinds.clone().next().unwrap_or(Kind::Plain);
                let long = kinds.clone().take_while(|&next| next == kind).count();
                let long = long.max(1);
                let piece: String = rest.by_ref().take(long).collect();
                kinds.by_ref().take(long).for_each(drop);
                let wide = measure.width(&piece, COMMAND, view.letters);
                let color = match kind {
                    Kind::Plain => model.palette.text,
                    Kind::Text => model.palette.accent_text,
                    Kind::Parameter => model.palette.text_secondary,
                };
                into.texts
                    .push(ink(color).run((x, self.row_top(at)), piece));
                x = x.saturating_add(signed(wide));
            }
        }
    }

    /// The command, what is suggested after it and the cursor.
    fn draw(
        &self,
        model: &Model,
        view: &EditorView,
        command: &wrap::Command,
        measure: &dyn TextMeasure,
        into: &mut DrawList,
    ) {
        let ink = |color| Ink {
            font: COMMAND,
            size: view.letters,
            color,
        };
        self.rows(model, view, command, measure, into);
        let (row, column) = command.cursor;
        let before: String = command
            .rows
            .get(row)
            .map(|text| text.chars().take(column).collect())
            .unwrap_or_default();
        let along = measure.width(&before, COMMAND, view.letters);
        let at = (self.left.saturating_add(signed(along)), self.row_top(row));
        if !command.suggestion.is_empty() {
            let grey = ink(model.palette.text_secondary);
            into.texts.push(grey.run(at, command.suggestion.clone()));
        }
        if model.focused {
            // A bar before the next character; it does not blink (T-D6).
            into.rounded.push(Rounded {
                area: Rect {
                    x: at.0,
                    y: at.1,
                    width: metrics::px(metrics::CURSOR_WIDTH, model.scale).max(1),
                    height: self.line,
                },
                radius: 0,
                color: model.palette.accent,
            });
        }
    }

    /// What `Tab` would write, against `end` on the first row, where it covers
    /// nothing of the command.
    fn say_completion(
        &self,
        model: &Model,
        view: &EditorView,
        command: &wrap::Command,
        end: i32,
        measure: &dyn TextMeasure,
        into: &mut DrawList,
    ) {
        let Some(completion) = &view.completion else {
            return;
        };
        let words = fill(model.language, Text::TabCompletes, &[completion]);
        let ink = Ink {
            font: TextStyle::Meta.font(),
            size: TextStyle::Meta.px(model.scale),
            color: model.palette.text_secondary,
        };
        let x = end.saturating_sub(signed(measure.width(&words, ink.font, ink.size)));
        let mut written = command.rows.first().cloned().unwrap_or_default();
        if command.cursor.0 == 0 {
            written.push_str(&command.suggestion);
        }
        let taken = measure.width(&written, COMMAND, view.letters);
        let clear = self
            .left
            .saturating_add(signed(taken + Space::Two.px(model.scale)));
        if x >= clear {
            let row = Rect {
                x,
                y: self.top,
                width: 0,
                height: self.line,
            };
            ink.beside(x, row, words, measure, into);
        }
    }
}

#[cfg(test)]
mod tests;
