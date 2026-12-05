//! How many changes the repository of each folder has (P18): asked once for
//! each new prompt, never while writing, and not at all if turned off.

use std::collections::HashMap;

use imperifex_domain::ports::ChangeCounts;
use imperifex_domain::shell_state::ShellState;

use super::{redraw_if, Core, WindowCommand};

#[derive(Default)]
pub(super) struct Changes {
    port: Option<Box<dyn ChangeCounts>>,
    /// By tab, the folder and the prompt last asked about.
    asked: HashMap<u32, (String, u32)>,
    /// By folder.
    known: HashMap<String, u32>,
}

impl Core {
    /// Where to ask for the changes of a repository, from now on.
    pub fn use_change_counts(&mut self, counts: Box<dyn ChangeCounts>) {
        self.changes.port = Some(counts);
    }

    /// Asks about the shells that wait with a prompt not asked about yet.
    pub(super) fn ask_changes(&mut self) {
        let Some(port) = self.changes.port.as_mut() else {
            return;
        };
        if !self.settings.git_changes {
            return;
        }
        for tab in &self.output.tabs {
            let terminal = tab.shell.terminal();
            let waits = matches!(terminal.shell, ShellState::Waiting(_));
            let Some(folder) = terminal.folder.as_ref().filter(|_| waits) else {
                continue;
            };
            let now = (folder.clone(), terminal.blocks.newest());
            if self.changes.asked.get(&tab.id) != Some(&now) {
                port.ask(folder);
                self.changes.asked.insert(tab.id, now);
            }
        }
    }

    /// Some counts were answered.
    pub fn changes_heard(&mut self) -> Vec<WindowCommand> {
        let Some(port) = self.changes.port.as_mut() else {
            return Vec::new();
        };
        let mut changed = false;
        for (folder, count) in port.heard() {
            let before = match count {
                Some(count) => self.changes.known.insert(folder, count),
                None => self.changes.known.remove(&folder),
            };
            changed |= before != count;
        }
        redraw_if(changed)
    }

    /// What to say of the changes of `folder`: nothing without any.
    pub(super) fn changes_of(&self, folder: Option<&str>) -> Option<u32> {
        let found = self.changes.known.get(folder?).copied();
        found.filter(|&count| count > 0 && self.settings.git_changes)
    }
}
