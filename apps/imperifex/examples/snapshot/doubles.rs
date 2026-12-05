//! What stands in for the system: a shell that writes its script and then
//! waits, and a history and a clipboard in memory.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::time::Duration;

use imperifex_domain::command_history;
use imperifex_domain::ports::{
    Clipboard, CommandHistory, LocalTime, Pty, PtyLauncher, PtyRead, Repository, SystemAppearance,
    Wake,
};
use imperifex_domain::theme::SystemColors;

/// The scene says the theme in the settings: the system is never asked for it.
pub struct NoAppearance;

impl SystemAppearance for NoAppearance {
    fn dark(&self) -> Result<bool, String> {
        Ok(true)
    }

    fn reduced_motion(&self) -> Result<bool, String> {
        Ok(false)
    }

    fn high_contrast(&self) -> Result<Option<SystemColors>, String> {
        Ok(None)
    }

    fn watch(&self, _changed: Wake) -> Result<(), String> {
        Ok(())
    }
}

/// Gives each shell opened the next script.
pub struct Scripts(RefCell<VecDeque<String>>);

impl Scripts {
    pub fn new(scripts: &[String]) -> Self {
        Self(RefCell::new(scripts.iter().cloned().collect()))
    }
}

impl PtyLauncher for Scripts {
    fn start(
        &self,
        _command_line: &str,
        _columns: u16,
        _rows: u16,
        _wake: Wake,
    ) -> Result<Box<dyn Pty>, String> {
        let script = self.0.borrow_mut().pop_front();
        let script = script.ok_or("the scene has no more tabs")?;
        Ok(Box::new(Scripted(Some(script))))
    }
}

struct Scripted(Option<String>);

impl Pty for Scripted {
    fn read(&mut self, _wait: Duration) -> PtyRead {
        match self.0.take() {
            Some(script) if !script.is_empty() => PtyRead::Data(script.into_bytes()),
            _ => PtyRead::Nothing,
        }
    }

    fn write(&mut self, _bytes: &[u8]) -> Result<(), String> {
        Ok(())
    }

    fn resize(&mut self, _columns: u16, _rows: u16) -> Result<(), String> {
        Ok(())
    }

    fn exit_code(&mut self) -> Result<Option<u32>, String> {
        Ok(None)
    }

    fn close(&mut self) {}

    fn process_id(&self) -> u32 {
        0
    }
}

/// The commands of the scene, whatever the profile.
pub struct Remembered(pub Vec<String>);

impl CommandHistory for Remembered {
    fn load(&self, _profile: &str) -> Result<Option<String>, String> {
        Ok(Some(
            self.0.iter().map(|c| command_history::line(c)).collect(),
        ))
    }

    fn append(&self, _profile: &str, _line: &str) -> Result<(), String> {
        Ok(())
    }

    fn replace(&self, _profile: &str, _text: &str) -> Result<(), String> {
        Ok(())
    }
}

/// Holds what is to be pasted into the editor.
pub struct Holding(pub String);

impl Clipboard for Holding {
    fn read(&self) -> Result<Option<String>, String> {
        Ok(Some(self.0.clone()))
    }

    fn write(&self, _text: &str) -> Result<(), String> {
        Ok(())
    }
}

/// The time and the branch of every block, made up.
pub struct MadeUp;

impl LocalTime for MadeUp {
    fn now(&self) -> (u8, u8) {
        (14, 2)
    }
}

impl Repository for MadeUp {
    fn head(&self, _folder: &str) -> Option<String> {
        Some("main".into())
    }
}
