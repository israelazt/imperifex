//! What `Tab` would write, said beside the command before it is pressed. The
//! names of a folder are read once for each prompt, not for each key.

use std::cell::RefCell;

use imperifex_domain::completion::{folder_of, options};
use imperifex_domain::editor::Editor;
use imperifex_domain::log_warn;
use imperifex_domain::ports::Folders;
use imperifex_domain::repository::is_on_the_network;

/// The names of a folder, and for which prompt they were read.
type Read = ((String, u32), Vec<(String, bool)>);

#[derive(Default)]
pub(super) struct Hint {
    read: RefCell<Option<Read>>,
}

impl Hint {
    /// What `Tab` would write in `editor`, with `current` the shell's folder
    /// and `prompt` the number of the prompt that waits. Nothing is read from
    /// the network without being asked for.
    pub fn of(
        &self,
        editor: &Editor,
        folders: Option<&dyn Folders>,
        current: Option<&str>,
        prompt: u32,
    ) -> Option<String> {
        let word = editor.pending_word()?;
        let folder = folder_of(&word, current).filter(|folder| !is_on_the_network(folder))?;
        let mut read = self.read.borrow_mut();
        let key = (folder, prompt);
        if read.as_ref().is_none_or(|(of, _)| *of != key) {
            let entries = folders?.entries(&key.0).unwrap_or_else(|error| {
                log_warn!("nothing to complete: {error}");
                Vec::new()
            });
            *read = Some((key, entries));
        }
        let (_, entries) = read.as_ref()?;
        let first = options(&word, entries).into_iter().next()?;
        (first != editor.written_since(word.start)).then_some(first)
    }
}
