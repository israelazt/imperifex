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
    /// By folder, as last read.
    branches: HashMap<String, String>,
}

impl Core {
    /// Where to ask for the changes of a repository, from now on.
    pub fn use_change_counts(&mut self, counts: Box<dyn ChangeCounts>) {
        self.changes.port = Some(counts);
    }

    /// Reads the branch, and asks about the changes, of the shells that wait
    /// with a prompt not looked at yet.
    pub(super) fn look_at_folders(&mut self) {
        for tab in &self.output.tabs {
            let terminal = tab.shell.terminal();
            let waits = matches!(terminal.shell, ShellState::Waiting(_));
            let Some(folder) = terminal.folder.as_ref().filter(|_| waits) else {
                continue;
            };
            let now = (folder.clone(), terminal.blocks.newest());
            if self.changes.asked.get(&tab.id) == Some(&now) {
                continue;
            }
            self.changes.asked.insert(tab.id, now);
            match self.facts.head(folder) {
                Some(branch) => self.changes.branches.insert(folder.clone(), branch),
                None => self.changes.branches.remove(folder),
            };
            let port = self.changes.port.as_mut();
            if let Some(port) = port.filter(|_| self.settings.git_changes) {
                port.ask(folder);
            }
        }
    }

    pub(super) fn branch_of(&self, folder: Option<&str>) -> Option<String> {
        self.changes.branches.get(folder?).cloned()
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
