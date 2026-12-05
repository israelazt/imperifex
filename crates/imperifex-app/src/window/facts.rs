//! What the blocks are told of when their commands start: the time, the branch
//! and, while they run, for how long.

use std::time::Duration;

use imperifex_domain::blocks::{duration, Started};
use imperifex_domain::ports::{LocalTime, Repository};
use imperifex_domain::repository::shown_folder;
use imperifex_domain::terminal::Terminal;
use imperifex_domain::view::BlockFacts;

use super::Core;

#[derive(Default)]
pub(super) struct Facts {
    time: Option<Box<dyn LocalTime>>,
    repository: Option<Box<dyn Repository>>,
    /// The user's folder, written as `~`.
    home: Option<String>,
    /// The time of the monotonic clock, as last told.
    pub now: Duration,
}

impl Facts {
    /// Gives their time and branch to the blocks of `terminal` that started.
    pub fn stamp(&self, (terminal, sent): (&mut Terminal, &mut Option<String>)) {
        if !terminal.blocks.has_unstamped() {
            return;
        }
        let mut sent = sent.take();
        for (id, folder) in terminal.blocks.take_unstamped() {
            let Some(time) = &self.time else { continue };
            let started = Started {
                at: time.now(),
                monotonic: self.now,
            };
            let repository = self.repository.as_deref();
            let branch = folder.and_then(|folder| repository?.head(&folder));
            terminal.blocks.stamp(id, started, branch);
            if let Some(command) = sent.take() {
                terminal.blocks.keep_command(id, command);
            }
        }
    }
}

impl Core {
    /// Where to ask what the blocks say of themselves, from now on.
    pub fn describe_blocks(
        &mut self,
        time: Box<dyn LocalTime>,
        repository: Box<dyn Repository>,
        home: Option<String>,
    ) {
        self.facts.time = Some(time);
        self.facts.repository = Some(repository);
        self.facts.home = home;
    }

    pub(super) fn block_facts(&self, terminal: &Terminal, id: u32) -> BlockFacts {
        let Some(facts) = terminal.blocks.facts(id) else {
            return BlockFacts::default();
        };
        let home = self.facts.home.as_deref();
        let running = facts
            .started
            .filter(|_| terminal.blocks.running() == Some(id));
        BlockFacts {
            folder: facts
                .folder
                .as_deref()
                .map(|folder| shown_folder(folder, home)),
            branch: facts.branch.clone(),
            repeatable: facts.command.is_some(),
            at: facts.started.map(
                |Started {
                     at: (hour, minute), ..
                 }| format!("{hour:02}:{minute:02}"),
            ),
            running: running.map(|started| {
                let ran = self.facts.now.saturating_sub(started.monotonic);
                duration(
                    self.language,
                    u64::try_from(ran.as_millis()).unwrap_or(u64::MAX),
                )
            }),
        }
    }
}
