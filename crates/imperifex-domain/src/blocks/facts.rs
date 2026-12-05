//! What is known of a block besides how it ended: where its command ran, on
//! which branch, and when it started. The terminal has no clock: whoever reads
//! the shell stamps the blocks that started.

use std::time::Duration;

use super::{Blocks, KEPT};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Facts {
    /// The folder the shell said before the prompt.
    pub folder: Option<String>,
    pub branch: Option<String>,
    pub started: Option<Started>,
    /// What was sent from the command editor.
    pub command: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Started {
    /// The hour, of 24, and the minute of the wall.
    pub at: (u8, u8),
    /// The time of a clock that only goes on, to say how long it has run.
    pub monotonic: Duration,
}

impl Blocks {
    pub fn facts(&self, id: u32) -> Option<&Facts> {
        self.facts.get(&id)
    }

    /// The number of the block whose command is running.
    pub fn running(&self) -> Option<u32> {
        self.running
    }

    /// The blocks that started and have not been stamped, each with its folder.
    /// They are not given again.
    pub fn take_unstamped(&mut self) -> Vec<(u32, Option<String>)> {
        let ids = std::mem::take(&mut self.unstamped);
        let folder = |id| {
            (
                id,
                self.facts.get(&id).and_then(|facts| facts.folder.clone()),
            )
        };
        ids.into_iter().map(folder).collect()
    }

    pub fn stamp(&mut self, id: u32, started: Started, branch: Option<String>) {
        if let Some(facts) = self.facts.get_mut(&id) {
            facts.started = Some(started);
            facts.branch = branch;
        }
    }

    pub fn has_unstamped(&self) -> bool {
        !self.unstamped.is_empty()
    }

    pub fn keep_command(&mut self, id: u32, command: String) {
        if let Some(facts) = self.facts.get_mut(&id) {
            facts.command = Some(command);
        }
    }

    pub(super) fn keep_folder(&mut self, id: u32, folder: Option<String>) {
        let facts = Facts {
            folder,
            ..Facts::default()
        };
        self.facts.insert(id, facts);
        while self.facts.len() > KEPT {
            self.facts.pop_first();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_keeps_its_folder_and_is_stamped_once_after_it_starts() {
        let mut blocks = Blocks::default();
        blocks.prompt(Some("C:\\a".into()));
        assert!(blocks.take_unstamped().is_empty(), "nothing ran yet");
        blocks.output();
        let started = Started {
            at: (14, 5),
            monotonic: Duration::from_secs(7),
        };
        let found = blocks.take_unstamped();
        assert_eq!(found, [(1, Some("C:\\a".into()))]);
        assert!(blocks.take_unstamped().is_empty());
        blocks.stamp(1, started, Some("main".into()));
        let facts = blocks.facts(1).expect("kept");
        assert_eq!(facts.started, Some(started));
        assert_eq!(facts.branch.as_deref(), Some("main"));
        assert_eq!(blocks.running(), Some(1));
    }
}
