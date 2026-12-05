//! The room around the rows of a block, from the guide's 6.2: over its first
//! row go the padding and the row of what is said of it; between the command
//! and its output, half a rem; under its last row, a rem; and between two
//! blocks, half.

use crate::grid::Mark;
use crate::scale::{Height, Space};

/// Of a block, over its first row: its padding and the row that says of it.
pub fn head(scale: f32) -> u32 {
    Space::Half.px(scale) + Height::Control.px(scale)
}

/// Of a block, under its last row.
pub fn foot(scale: f32) -> u32 {
    Space::One.px(scale)
}

/// The room over a row of the screen with that `mark`.
pub fn over(mark: Option<Mark>, scale: f32) -> u32 {
    match mark {
        // Also under the block before, and between the two.
        Some(Mark::Prompt { .. }) => foot(scale) + Space::Half.px(scale) + head(scale),
        Some(Mark::Output(_)) => Space::Half.px(scale),
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_starts_five_rems_under_the_one_before() {
        let prompt = Mark::Prompt {
            id: 1,
            silent: None,
        };
        // A rem under the one before, half between, and three and a half of
        // its own over the command.
        assert_eq!(over(Some(prompt), 1.0), 80);
        assert_eq!(over(Some(prompt), 1.0), foot(1.0) + 8 + head(1.0));
        assert_eq!(over(Some(Mark::Output(1)), 1.5), 12);
        assert_eq!(over(None, 1.0), 0);
    }
}
