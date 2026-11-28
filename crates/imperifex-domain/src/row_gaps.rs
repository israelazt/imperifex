//! The room left between rows of the output, where one block ends and the next
//! one starts (T-D30), and which rows fit with it when what is seen is
//! anchored at the bottom (T-D22).
//!
//! The console knows nothing of it: it keeps its rows and columns, and what no
//! longer fits goes out of sight at the top.

/// Which rows of a view have room above them, and how much.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RowGaps {
    gap: u32,
    /// Rows of the view, from the top down.
    above: Vec<usize>,
}

impl RowGaps {
    pub fn new(gap: u32, above: Vec<usize>) -> Self {
        Self { gap, above }
    }

    /// The room above the row `row` itself.
    pub fn before(&self, row: usize) -> u32 {
        if self.above.contains(&row) {
            self.gap
        } else {
            0
        }
    }

    /// From the top of the view to the top of the row `row`, `tall` each.
    pub fn top(&self, row: usize, tall: u32) -> u32 {
        let gaps = self.above.iter().take_while(|&&at| at <= row).count();
        let pixels = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
        pixels(row)
            .saturating_mul(tall)
            .saturating_add(pixels(gaps).saturating_mul(self.gap))
    }

    /// How many rows end within `room`.
    pub fn rows_in(&self, room: u32, tall: u32) -> usize {
        let tall = tall.max(1);
        let most = usize::try_from(room / tall).unwrap_or(0);
        (0..most)
            .rev()
            .find(|&row| self.top(row, tall).saturating_add(tall) <= room)
            .map_or(0, |row| row + 1)
    }

    /// The row `y` from the top of the view is on; the room above a row is
    /// taken as part of the one before it.
    pub fn row_at(&self, y: u32, tall: u32, rows: usize) -> usize {
        (0..rows)
            .rev()
            .find(|&row| self.top(row, tall) <= y)
            .unwrap_or(0)
    }
}

/// What there is to anchor. Rows are counted from the first one of the screen:
/// negative ones are of the history.
#[derive(Debug, Clone, Copy)]
pub struct Anchor {
    /// The oldest row there is.
    pub oldest: isize,
    /// The row after the last one to be shown.
    pub end: isize,
    /// How many rows the view was moved back.
    pub back: usize,
    /// Pixels there are for the rows.
    pub room: u32,
    pub tall: u32,
    pub gap: u32,
    /// The most rows that are shown at once: those of the screen.
    pub most: usize,
}

/// The rows that are seen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Anchored {
    /// The row at the top.
    pub first: isize,
    /// The pixels they take, with the room between them.
    pub height: u32,
    pub gaps: RowGaps,
    /// How much further back than the history the view can be moved, so that
    /// the oldest row is reached.
    pub hidden: usize,
}

impl Anchor {
    /// How many of `rows`, taken in that order, fit.
    fn fit(&self, rows: impl Iterator<Item = isize>, starts: &dyn Fn(isize) -> bool) -> usize {
        let mut used = 0u32;
        rows.take(self.most)
            .take_while(|&row| {
                let gap = if starts(row) { self.gap } else { 0 };
                used = used.saturating_add(self.tall).saturating_add(gap);
                used <= self.room
            })
            .count()
    }

    /// The last rows that fit before where the view was moved to; at the top of
    /// the history, the first ones. `starts` says whether a row has room above.
    pub fn rows(&self, starts: &dyn Fn(isize) -> bool) -> Anchored {
        let from_the_top = self.fit(self.oldest..self.end, starts);
        let back = isize::try_from(self.back).unwrap_or(isize::MAX);
        let bottom = self.end.saturating_sub(back).max(self.oldest);
        let upward = self.fit((self.oldest..bottom).rev(), starts);
        let mut first = bottom.saturating_sub_unsigned(upward);
        let mut count = upward;
        if first == self.oldest {
            count = from_the_top;
        }
        first = first.max(self.oldest);
        let above: Vec<usize> = (0..count)
            .filter(|&row| starts(first.saturating_add_unsigned(row)))
            .collect();
        let gaps = RowGaps::new(self.gap, above);
        let height = match count.checked_sub(1) {
            Some(last) => gaps.top(last, self.tall).saturating_add(self.tall),
            None => 0,
        };
        // Moved back this far, the view starts at the oldest row.
        let furthest = self.end.saturating_sub(self.oldest);
        let furthest = furthest.saturating_sub_unsigned(from_the_top);
        let hidden = furthest.saturating_add(self.oldest);
        Anchored {
            first,
            height,
            gaps,
            hidden: usize::try_from(hidden).unwrap_or(0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rows of 20 with 16 between blocks, in room for ten of them.
    fn anchor(oldest: isize, end: isize, back: usize) -> Anchor {
        Anchor {
            oldest,
            end,
            back,
            room: 200,
            tall: 20,
            gap: 16,
            most: 24,
        }
    }

    #[test]
    fn each_row_is_lower_by_the_room_left_above_it_and_those_before() {
        let gaps = RowGaps::new(16, vec![0, 3]);
        let tops: Vec<_> = (0..5).map(|row| gaps.top(row, 20)).collect();
        assert_eq!(tops, [16, 36, 56, 92, 112]);
        assert_eq!(gaps.rows_in(112, 20), 4);
        assert_eq!(gaps.rows_in(111, 20), 3);
        assert_eq!((gaps.before(3), gaps.before(2)), (16, 0));
        // In the room above the fourth row, it is still the third.
        assert_eq!(gaps.row_at(80, 20, 5), 2);
        assert_eq!(gaps.row_at(92, 20, 5), 3);
        assert_eq!(gaps.row_at(0, 20, 5), 0);
    }

    #[test]
    fn with_no_blocks_all_that_fits_is_shown_down_to_the_end() {
        let found = anchor(-30, 5, 0).rows(&|_| false);
        assert_eq!((found.first, found.height), (-5, 200));
        // As without gaps: five rows of the screen are the end of it.
        assert_eq!(found.hidden, 0);
    }

    #[test]
    fn the_room_between_blocks_pushes_rows_out_at_the_top() {
        let starts = |row| row == 4 || row == 6;
        let found = anchor(0, 12, 0).rows(&starts);
        // 200 hold eight rows of 20 and two gaps of 16, not the ten of before.
        assert_eq!((found.first, found.height), (4, 192));
        assert_eq!(found.gaps, RowGaps::new(16, vec![0, 2]));
    }

    #[test]
    fn however_many_the_gaps_moving_back_reaches_the_oldest_row() {
        let starts = |row: isize| row.rem_euclid(2) == 0;
        let all = anchor(-6, 14, 0);
        let hidden = all.rows(&starts).hidden;
        let furthest = Anchor {
            back: 6 + hidden,
            ..all
        };
        assert_eq!(furthest.rows(&starts).first, -6);
        let one_less = Anchor {
            back: 6 + hidden - 1,
            ..all
        };
        assert_eq!(one_less.rows(&starts).first, -5);
    }

    #[test]
    fn what_all_fits_stays_whole_wherever_the_view_was_moved() {
        let starts = |row| row == 0;
        for back in [0, 1, 50] {
            let found = anchor(0, 4, back).rows(&starts);
            assert_eq!((found.first, found.height), (0, 96), "{back}");
            assert_eq!(found.hidden, 0);
        }
    }
}
