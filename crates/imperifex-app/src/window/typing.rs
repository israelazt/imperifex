//! The command editor of the window: while it is shown, what it does with each
//! key, how a command reaches the shell and what is remembered of it.

use imperifex_domain::command_history::{is_kept, line, read};
use imperifex_domain::completion::{folder_of, options, Word};
use imperifex_domain::editor::{editor_key, Editor, Outcome};
use imperifex_domain::font::pixels_of_points;
use imperifex_domain::i18n::Text;
use imperifex_domain::input::{KeyInput, NamedKey};
use imperifex_domain::integration::submission;
use imperifex_domain::log_warn;
use imperifex_domain::ports::{CommandHistory, Folders};
use imperifex_domain::shell::profile_of;
use imperifex_domain::shell_state::ShellState;
use imperifex_domain::view::EditorView;

use super::completion::Hint;
use super::{redraw_if, Core, WindowCommand};
use crate::shell_tab::ShellTab;

/// What `Ctrl`+`C` is to a shell.
const INTERRUPT: &[u8] = b"\x03";

/// What is being written in a tab.
#[derive(Default)]
pub(super) struct Draft {
    editor: Editor,
    /// Whose history it is.
    profile: String,
    /// The last command could not be sent whole.
    refused: bool,
}

#[derive(Default)]
pub(super) struct Typing {
    /// That of the tab seen.
    draft: Draft,
    /// Chosen in the settings, and turned on and off while the window is open.
    pub on: bool,
    store: Option<Box<dyn CommandHistory>>,
    /// Where `Tab` looks for names.
    folders: Option<Box<dyn Folders>>,
    hint: Hint,
}

impl Typing {
    pub fn new(on: bool) -> Self {
        Self {
            on,
            ..Self::default()
        }
    }

    /// Starts with the history of the profile whose shell `line` opened.
    pub fn start(&mut self, line: &str) {
        self.draft = Draft {
            profile: profile_of(line).to_string(),
            ..Draft::default()
        };
        self.draft.editor = Editor::new(self.remembered());
    }

    /// Changes what is being written with what another tab kept.
    pub fn swap(&mut self, other: &mut Draft) {
        std::mem::swap(&mut self.draft, other);
    }

    /// The commands of the profile's file, which is cut if it grew too long.
    /// A history that cannot be read is an empty one.
    fn remembered(&self) -> Vec<String> {
        let Some(store) = &self.store else {
            return Vec::new();
        };
        let text = store.load(&self.draft.profile).unwrap_or_else(|error| {
            log_warn!("no history: {error}");
            None
        });
        let (commands, excess) = read(&text.unwrap_or_default());
        if excess {
            let cut: String = commands.iter().map(|command| line(command)).collect();
            if let Err(error) = store.replace(&self.draft.profile, &cut) {
                log_warn!("the history was not cut: {error}");
            }
        }
        commands
    }

    /// Offers the editor the paths that `word` can be, looking from the
    /// shell's folder. `false` if there is none.
    fn complete(&mut self, word: &Word, current: Option<&str>) -> bool {
        let (Some(folders), Some(folder)) = (&self.folders, folder_of(word, current)) else {
            return false;
        };
        let entries = folders.entries(&folder).unwrap_or_else(|error| {
            log_warn!("nothing to complete: {error}");
            Vec::new()
        });
        self.draft.editor.offer(word.start, options(word, &entries))
    }

    /// Writes a paste in the editor; `false` if there was nothing to write.
    pub fn paste(&mut self, text: &str) -> bool {
        self.draft.editor.paste(text);
        self.draft.refused = false;
        !text.is_empty()
    }

    /// Puts the cursor where the mouse was pressed.
    pub fn place_cursor(&mut self, line: usize, column: usize) {
        self.draft.editor.move_to(line, column);
    }

    /// Writes `command` in the history if it is to be kept, and says if it was.
    fn remember(&self, command: &str) -> bool {
        let kept = is_kept(command, self.draft.editor.last());
        if let (true, Some(store)) = (kept, &self.store) {
            if let Err(error) = store.append(&self.draft.profile, &line(command)) {
                log_warn!("the command was not kept: {error}");
            }
        }
        kept
    }

    /// The prompt after which the editor takes the command, if it is to be
    /// shown: the shell of `tab` waits for one and no program has the screen
    /// or the mouse.
    pub fn prompt<'a>(&self, tab: &'a ShellTab) -> Option<&'a [String]> {
        let terminal = tab.terminal();
        let taken = terminal.on_alternate_screen() || terminal.modes.mouse.is_on();
        match &terminal.shell {
            ShellState::Waiting(prompt) if self.on && tab.integrated() && !taken => Some(prompt),
            _ => None,
        }
    }
}

impl Core {
    /// Where the commands run in the editor are kept from now on. Before the
    /// shell is opened.
    pub fn keep_history(&mut self, store: Box<dyn CommandHistory>) {
        self.typing.store = Some(store);
    }

    /// Where `Tab` looks for names from now on.
    pub fn use_folders(&mut self, folders: Box<dyn Folders>) {
        self.typing.folders = Some(folders);
    }

    /// Turns the editor on, or off to write in the shell itself.
    pub fn toggle_editor(&mut self) -> Vec<WindowCommand> {
        self.typing.on = !self.typing.on;
        vec![WindowCommand::Redraw]
    }

    pub(super) fn editor_view(&self) -> Option<EditorView> {
        let tab = self.output.tab()?;
        let prompt = self.typing.prompt(tab)?;
        let terminal = tab.terminal();
        let current = terminal.folder.as_deref();
        let completion = self.typing.hint.of(
            &self.typing.draft.editor,
            self.typing.folders.as_deref(),
            current,
            terminal.blocks.newest(),
        );
        let editor = &self.typing.draft.editor;
        let letters = pixels_of_points(self.font_points(), self.scale);
        Some(EditorView {
            prompt: prompt.to_vec(),
            lines: editor.text().split('\n').map(str::to_string).collect(),
            cursor: editor.cursor(),
            suggestion: editor.suggestion().to_string(),
            refused: self.typing.draft.refused,
            // A size of letters is far inside what these hold, never negative.
            letters: letters.round().max(0.0) as u32,
            changes: self.changes_of(current),
            folder: current.map(|folder| self.facts.shown(folder)),
            branch: self.branch_of(current),
            completion,
        })
    }

    /// A key goes to the editor while it is shown, and else to the shell.
    pub fn typed(&mut self, input: &KeyInput) -> Vec<WindowCommand> {
        // A key that writes something is a no to a paste that was asked about.
        let writes = input.key.is_some() || input.text.is_some();
        if let Some(done) = self.key_on_renaming(input) {
            return done;
        }
        if let Some(done) = self.key_on_settings(input) {
            return done;
        }
        if let Some(done) = self.key_on_search(input) {
            return done;
        }
        if let Some(done) = self.key_on_header(input) {
            return done;
        }
        // `Esc` with the menu of profiles open only closes it.
        if writes && self.strip.close_menu() && input.key == Some(NamedKey::Escape) {
            return redraw_if(true);
        }
        let pasted = writes && self.pasting.forget();
        let warned = (writes && self.strip.forget()) || pasted;
        if let Some(done) = writes.then(|| self.key_on_selection(input)).flatten() {
            return done;
        }
        let unselected = writes && self.pointing.unselect();
        let mut commands = self.key_to_editor_or_shell(input);
        if (warned || unselected) && commands.is_empty() {
            commands = redraw_if(true);
        }
        commands
    }

    fn key_to_editor_or_shell(&mut self, input: &KeyInput) -> Vec<WindowCommand> {
        let tab = self.output.tab();
        if tab.is_some_and(|tab| self.typing.prompt(tab).is_some()) {
            if let Some(done) = self.key_on_blocks(input) {
                return done;
            }
        }
        let Some(tab) = self.output.tab_mut() else {
            return Vec::new();
        };
        if self.typing.prompt(tab).is_none() {
            let moved = tab.typed(input).unwrap_or_else(|error| {
                log_warn!("the key did not reach the shell: {error}");
                false
            });
            return redraw_if(moved);
        }
        let Some(key) = editor_key(input) else {
            return Vec::new();
        };
        match self.typing.draft.editor.apply(key) {
            Outcome::Unchanged => Vec::new(),
            Outcome::Changed => {
                self.typing.draft.refused = false;
                tab.to_screen();
                redraw_if(true)
            }
            Outcome::Interrupt => {
                if let Err(error) = tab.send(INTERRUPT) {
                    log_warn!("Ctrl+C did not reach the shell: {error}");
                }
                Vec::new()
            }
            Outcome::Run(command) => self.run(&command),
            Outcome::Complete(word) => {
                tab.to_screen();
                let current = tab.terminal().folder.as_deref();
                redraw_if(self.typing.complete(&word, current))
            }
        }
    }

    /// Runs the command of a block again, if the shell is waiting for one (P17).
    /// What is written in the editor stays.
    pub(super) fn repeat_block(&mut self, id: u32) -> Vec<WindowCommand> {
        let tab = self.output.tab();
        let facts = tab.and_then(|tab| tab.terminal().blocks.facts(id));
        let Some(command) = facts.and_then(|facts| facts.command.clone()) else {
            return Vec::new();
        };
        let waiting = tab.is_some_and(|tab| self.typing.prompt(tab).is_some());
        let Some(tab) = self.output.tab_mut().filter(|_| waiting) else {
            self.say(Text::CannotRepeat);
            return redraw_if(true);
        };
        let Some(sent) = submission(&command, tab.terminal().modes, tab.integrated()) else {
            return Vec::new();
        };
        if let Err(error) = tab.send(&sent) {
            log_warn!("the command did not reach the shell: {error}");
            return Vec::new();
        }
        tab.sent = Some(command);
        tab.running();
        self.chosen.clear();
        redraw_if(true)
    }

    /// Sends the command of the editor to the shell. What cannot be sent whole
    /// stays written, and the editor says why.
    fn run(&mut self, command: &str) -> Vec<WindowCommand> {
        let Some(tab) = self.output.tab_mut() else {
            return Vec::new();
        };
        let modes = tab.terminal().modes;
        // Only a PowerShell has the integration so far.
        let Some(sent) = submission(command, modes, tab.integrated()) else {
            self.typing.draft.refused = true;
            return redraw_if(true);
        };
        if let Err(error) = tab.send(&sent) {
            log_warn!("the command did not reach the shell: {error}");
            return Vec::new();
        }
        self.typing.draft.refused = false;
        self.chosen.clear();
        let kept = self.typing.remember(command);
        self.typing.draft.editor.sent(kept);
        // An empty one only gets another prompt.
        if !command.trim().is_empty() {
            tab.sent = Some(command.to_string());
            tab.running();
        }
        redraw_if(true)
    }
}
