//! What the blocks are told of when their commands start: the time, the branch
//! and, while they run, for how long.

use std::time::Duration;

use imperifex_domain::blocks::{duration, Started};
use imperifex_domain::ports::{LocalTime, Repository};
use imperifex_domain::repository::shown_folder;
use imperifex_domain::terminal::Terminal;
use imperifex_domain::view::BlockFacts;

use super::{redraw_if, Core, WindowCommand};

#[derive(Default)]
pub(super) struct Facts {
    time: Option<Box<dyn LocalTime>>,
    repository: Option<Box<dyn Repository>>,
    /// The user's folder, written as `~`.
    home: Option<String>,
    /// The time of the monotonic clock, as last told.
    pub now: Duration,
    /// The whole seconds last told of the command seen running.
    second: Option<u64>,
}

impl Facts {
    pub fn head(&self, folder: &str) -> Option<String> {
        self.repository.as_deref()?.head(folder)
    }

    pub fn shown(&self, folder: &str) -> String {
        shown_folder(folder, self.home.as_deref())
    }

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
            // Told once a second: whole ones.
            running: running.map(|started| {
                let ran = self.facts.now.saturating_sub(started.monotonic);
                duration(self.language, ran.as_secs().saturating_mul(1000))
            }),
        }
    }

    /// When the command whose time is in view started; `None` if no running
    /// command is seen, so that nothing has to be drawn as time passes (T-D6).
    fn running_in_view(&self) -> Option<Duration> {
        let terminal = self.output.tab()?.terminal();
        let id = terminal.blocks.running()?;
        let started = terminal.blocks.facts(id)?.started?;
        let seen = self.block_views();
        let said = seen
            .iter()
            .any(|block| block.id == id && block.head.is_some());
        said.then_some(started.monotonic)
    }

    /// Draws again if the command in view has run for one more second.
    pub(super) fn tick(&mut self) -> Vec<WindowCommand> {
        let second = self
            .running_in_view()
            .map(|started| self.facts.now.saturating_sub(started).as_secs());
        let more = second.is_some() && second != self.facts.second;
        self.facts.second = second;
        redraw_if(more)
    }

    /// How long until the time of the command in view changes.
    pub(super) fn ticks_in(&self, now: Duration) -> Option<Duration> {
        let ran = now.saturating_sub(self.running_in_view()?);
        let past = Duration::from_nanos(u64::from(ran.subsec_nanos()));
        Some(Duration::from_secs(1).saturating_sub(past))
    }
}
