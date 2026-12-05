//! The blocks chosen (P19): one with a click or the keyboard, several with
//! `Shift` or `Ctrl`. The blocks go by number, which is their order on screen.

use std::collections::BTreeSet;

use crate::grid::Mark;
use crate::terminal::Terminal;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Chosen {
    ids: BTreeSet<u32>,
    /// Where a range starts.
    anchor: u32,
    /// The last one gone to, from which the keyboard goes on.
    last: u32,
}

impl Chosen {
    pub fn contains(&self, id: u32) -> bool {
        self.ids.contains(&id)
    }

    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    /// From the top down.
    pub fn ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.ids.iter().copied()
    }

    pub fn clear(&mut self) {
        self.ids.clear();
    }

    pub fn only(&mut self, id: u32) {
        self.ids = BTreeSet::from([id]);
        (self.anchor, self.last) = (id, id);
    }

    /// A click chooses `id` alone, or lets go of it if it was.
    pub fn click(&mut self, id: u32) {
        if self.ids.len() == 1 && self.contains(id) {
            self.clear();
        } else {
            self.only(id);
        }
    }

    /// Adds `id`, or takes it away.
    pub fn toggle(&mut self, id: u32) {
        if !self.ids.remove(&id) {
            self.ids.insert(id);
        }
        (self.anchor, self.last) = (id, id);
    }

    /// Chooses all of `there` from where the range starts to `id`.
    pub fn reach(&mut self, id: u32, there: &[u32]) {
        if self.is_empty() {
            return self.only(id);
        }
        let range = self.anchor.min(id)..=self.anchor.max(id);
        self.ids = there
            .iter()
            .copied()
            .filter(|found| range.contains(found))
            .collect();
        self.last = id;
    }

    /// Goes to the block before the last one gone to, or to the next, among
    /// `there`, and says which. With none chosen, back is the newest one; past
    /// the newest lets go.
    pub fn step(&mut self, back: bool, there: &[u32]) -> Option<u32> {
        let found = if self.is_empty() {
            there.last().copied().filter(|_| back)
        } else if back {
            let before = there.iter().rev().find(|&&id| id < self.last);
            before.or(there.first()).copied()
        } else {
            there.iter().find(|&&id| id > self.last).copied()
        };
        match found {
            Some(id) => self.only(id),
            None => self.clear(),
        }
        found
    }
}

/// The blocks that ran something and are still kept: the line of the screen
/// where each starts, and its number, from the top down.
pub fn ran(terminal: &Terminal) -> Vec<(usize, u32)> {
    let screen = terminal.screen();
    let blocks = &terminal.blocks;
    (0..screen.lines())
        .filter_map(|line| match screen.mark_of(line) {
            Some(Mark::Prompt { id, .. }) => Some((line, id)),
            _ => None,
        })
        .filter(|&(_, id)| blocks.ran(id).is_some() || blocks.running() == Some(id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const THERE: [u32; 4] = [2, 3, 5, 8];

    fn ids(chosen: &Chosen) -> Vec<u32> {
        chosen.ids().collect()
    }

    #[test]
    fn a_click_chooses_one_and_lets_go_of_it_the_second_time() {
        let mut chosen = Chosen::default();
        chosen.click(3);
        chosen.click(5);
        assert_eq!(ids(&chosen), [5]);
        chosen.click(5);
        assert!(chosen.is_empty());
    }

    #[test]
    fn ctrl_adds_and_takes_away_and_shift_takes_the_range() {
        let mut chosen = Chosen::default();
        chosen.reach(5, &THERE);
        assert_eq!(ids(&chosen), [5], "with none it is only that one");
        chosen.reach(2, &THERE);
        assert_eq!(ids(&chosen), [2, 3, 5]);
        chosen.reach(8, &THERE);
        assert_eq!(ids(&chosen), [5, 8], "from where it started");
        chosen.toggle(2);
        chosen.toggle(8);
        assert_eq!(ids(&chosen), [2, 5]);
        chosen.click(5);
        assert_eq!(ids(&chosen), [5], "a click leaves only that one");
    }

    #[test]
    fn the_keyboard_goes_back_from_the_newest_and_past_it_lets_go() {
        let mut chosen = Chosen::default();
        assert_eq!(chosen.step(false, &THERE), None);
        assert_eq!(chosen.step(true, &THERE), Some(8));
        assert_eq!(chosen.step(true, &THERE), Some(5));
        assert_eq!(chosen.step(false, &THERE), Some(8));
        assert_eq!(chosen.step(false, &THERE), None);
        assert!(chosen.is_empty());
        chosen.only(2);
        assert_eq!(chosen.step(true, &THERE), Some(2), "there is no more");
    }
}
