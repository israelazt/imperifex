//! Where a place of the window falls on the grid: the cell, the line of the
//! text and whether it is on the output at all.

use imperifex_domain::selection::Spot;
use imperifex_domain::view::Point;

use super::super::output::Layout;
use super::super::Core;

/// Where a place of the window falls on the grid as drawn.
#[derive(Debug, Clone, Copy)]
pub(super) struct OnGrid {
    /// The cell of what is seen, or the closest one.
    pub column: usize,
    right_half: bool,
    /// Its row of the screen: negative ones are of the history.
    pub screen_row: isize,
}

impl OnGrid {
    /// The cell as a program is told of it; `None` over the history.
    pub fn cell(self) -> Option<(u16, u16)> {
        let column = u16::try_from(self.column).ok()?;
        let row = u16::try_from(self.screen_row).ok()?;
        Some((column, row))
    }
}

impl Core {
    pub(super) fn on_grid(&self, (x, y): Point) -> Option<OnGrid> {
        let Layout { area, first, .. } = self.layout()?;
        let cell = self.output.cell()?;
        let screen = self.output.tab()?.terminal().screen();
        let (wide, tall) = (cell.width.max(1), cell.height.max(1));
        let columns = usize::try_from(area.width / wide).unwrap_or(0);
        let columns = columns.min(screen.columns());
        let rows = usize::try_from(area.height / tall).unwrap_or(0);
        let rows = rows.min(screen.rows());
        let (last_column, last_row) = (columns.checked_sub(1)?, rows.checked_sub(1)?);
        let from = |at: i32, start: i32| u32::try_from(at.saturating_sub(start)).unwrap_or(0);
        let across = from(x, area.x);
        let column = usize::try_from(across / wide).unwrap_or(0);
        let right_half = column > last_column || across % wide >= wide / 2;
        let row = usize::try_from(from(y, area.y) / tall).unwrap_or(0);
        let row = row.min(last_row);
        Some(OnGrid {
            column: column.min(last_column),
            right_half,
            screen_row: first.saturating_add_unsigned(row),
        })
    }

    /// The top and bottom of where the output is: all its room down to where
    /// the grid ends.
    pub(super) fn output_rows(&self) -> Option<(i32, i32)> {
        let Layout { area, .. } = self.layout()?;
        let top = self.output.top()?;
        let tall = i32::try_from(area.height).unwrap_or(i32::MAX);
        Some((top, area.y.saturating_add(tall)))
    }

    pub(super) fn on_output(&self, (x, y): Point) -> bool {
        let Some(Layout { area, .. }) = self.layout() else {
            return false;
        };
        let right = i64::from(area.x) + i64::from(area.width);
        let across = x >= area.x && i64::from(x) < right;
        across
            && self
                .output_rows()
                .is_some_and(|(top, bottom)| (top..bottom).contains(&y))
    }

    pub(super) fn spot(&self, at: Point) -> Option<Spot> {
        let found = self.on_grid(at)?;
        let added = self.output.tab()?.terminal().screen().history_added();
        let added = i64::try_from(added).unwrap_or(i64::MAX);
        Some(Spot {
            line: added.saturating_add(found.screen_row as i64),
            column: found.column,
            right_half: found.right_half,
        })
    }
}
