//! The room left between rows of the output, where one block ends and the next
//! one starts (T-D30), and which rows fit with it when what is seen is
//! anchored at the bottom (T-D22).
//!
//! The console knows nothing of it: it keeps its rows and columns, and what no
//! longer fits goes out of sight at the top.

/// Which rows of a view have room above them, and how much each.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RowGaps {
    /// Rows of the view, from the top down, with the room over each.
    above: Vec<(usize, u32)>,
}

impl RowGaps {
    pub fn new(above: Vec<(usize, u32)>) -> Self {
        Self { above }
    }

    /// The room above the row `row` itself.
    pub fn before(&self, row: usize) -> u32 {
        let found = self.above.iter().find(|&&(at, _)| at == row);
        found.map_or(0, |&(_, room)| room)
    }

    /// From the top of the view to the top of the row `row`, `tall` each.
    pub fn top(&self, row: usize, tall: u32) -> u32 {
        let over = self.above.iter().take_while(|&&(at, _)| at <= row);
        let room = over.fold(0u32, |all, &(_, room)| all.saturating_add(room));
        let rows = u32::try_from(row).unwrap_or(u32::MAX);
        rows.saturating_mul(tall).saturating_add(room)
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
    fn fit(&self, rows: impl Iterator<Item = isize>, room_over: &dyn Fn(isize) -> u32) -> usize {
        let mut used = 0u32;
        rows.take(self.most)
            .take_while(|&row| {
                used = used
                    .saturating_add(self.tall)
                    .saturating_add(room_over(row));
                used <= self.room
            })
            .count()
    }

    /// The last rows that fit before where the view was moved to; at the top of
    /// the history, the first ones. `room_over` says what room a row has above.
    pub fn rows(&self, room_over: &dyn Fn(isize) -> u32) -> Anchored {
        let from_the_top = self.fit(self.oldest..self.end, room_over);
        let back = isize::try_from(self.back).unwrap_or(isize::MAX);
        let bottom = self.end.saturating_sub(back).max(self.oldest);
        let upward = self.fit((self.oldest..bottom).rev(), room_over);
        let mut first = bottom.saturating_sub_unsigned(upward);
        let mut count = upward;
        if first == self.oldest {
            count = from_the_top;
        }
        first = first.max(self.oldest);
        let above = (0..count)
            .map(|row| (row, room_over(first.saturating_add_unsigned(row))))
            .filter(|&(_, room)| room > 0)
            .collect();
        let gaps = RowGaps::new(above);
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
            most: 24,
        }
    }

    #[test]
    fn each_row_is_lower_by_the_room_left_above_it_and_those_before() {
        let gaps = RowGaps::new(vec![(0, 16), (3, 16)]);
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
        let found = anchor(-30, 5, 0).rows(&|_| 0);
        assert_eq!((found.first, found.height), (-5, 200));
        // As without gaps: five rows of the screen are the end of it.
        assert_eq!(found.hidden, 0);
    }

    #[test]
    fn the_room_between_blocks_pushes_rows_out_at_the_top() {
        let starts = |row| if row == 4 || row == 6 { 16 } else { 0 };
        let found = anchor(0, 12, 0).rows(&starts);
        // 200 hold eight rows of 20 and two gaps of 16, not the ten of before.
        assert_eq!((found.first, found.height), (4, 192));
        assert_eq!(found.gaps, RowGaps::new(vec![(0, 16), (2, 16)]));
    }

    #[test]
    fn however_many_the_gaps_moving_back_reaches_the_oldest_row() {
        let starts = |row: isize| if row.rem_euclid(2) == 0 { 16 } else { 0 };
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
        let starts = |row| if row == 0 { 16 } else { 0 };
        for back in [0, 1, 50] {
            let found = anchor(0, 4, back).rows(&starts);
            assert_eq!((found.first, found.height), (0, 96), "{back}");
            assert_eq!(found.hidden, 0);
        }
    }

    #[test]
    fn each_row_may_have_its_own_room() {
        let gaps = RowGaps::new(vec![(0, 80), (1, 8)]);
        assert_eq!([0, 1, 2].map(|row| gaps.top(row, 20)), [80, 108, 128]);
        assert_eq!((gaps.before(0), gaps.before(1)), (80, 8));
        assert_eq!(gaps.rows_in(128, 20), 2);
    }
}
