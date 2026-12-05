//! Doing what a command of the program asks, however it was asked.

use imperifex_domain::commands::Command;
use imperifex_domain::view::Action;
use imperifex_domain::zoom::ZoomStep;

use super::{Core, WindowCommand};

impl Core {
    pub fn perform(&mut self, command: Command) -> Vec<WindowCommand> {
        match command {
            Command::PageBack => self.page_view(true),
            Command::PageForward => self.page_view(false),
            Command::Paste => self.paste(),
            Command::Copy => self.copy_selection(),
            Command::NextTab => self.next_tab(false),
            Command::PreviousTab => self.next_tab(true),
            Command::Settings => self.open_settings(),
            Command::ZoomIn => self.zoom(ZoomStep::In),
            Command::ZoomOut => self.zoom(ZoomStep::Out),
            Command::ZoomReset => self.zoom(ZoomStep::Reset),
            Command::ToggleEditor => self.toggle_editor(),
            Command::Search => self.toggle_search(),
            Command::NewTab => self.apply(Action::NewTab(None)),
            Command::CloseTab => self.close_active_tab(),
        }
    }
}
