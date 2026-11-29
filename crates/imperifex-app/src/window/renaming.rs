//! Renaming a tab (T8.2): while its field is open the keys and the pastes are
//! written in it, and doing anything else accepts it.

use imperifex_domain::input::{KeyInput, NamedKey};
use imperifex_domain::tab_name::{NameField, Renamed};
use imperifex_domain::view::{Action, RenamingView};

use super::{redraw_if, Core, WindowCommand};

/// The field, and the number of the tab it names.
#[derive(Debug)]
pub(super) struct Renaming {
    tab: u32,
    field: NameField,
}

impl Renaming {
    pub fn is_of(&self, tab: u32) -> bool {
        self.tab == tab
    }
}

impl Core {
    /// Opens the field on the tab at `index`, and goes to it.
    pub(super) fn start_renaming(&mut self, index: usize) -> Vec<WindowCommand> {
        self.switch_to(index);
        self.strip.close_menu();
        self.page.close();
        self.finding.close();
        self.pointing.unselect();
        let Some(tab) = self.output.tabs.get(index) else {
            return Vec::new();
        };
        // Asked again on the same tab, what is written stays.
        if !matches!(&self.strip.renaming, Some(open) if open.is_of(tab.id)) {
            let name = tab.title(self.language);
            self.strip.renaming = Some(Renaming {
                tab: tab.id,
                field: NameField::new(&name),
            });
        }
        redraw_if(true)
    }

    pub(super) fn renaming_view(&self) -> Option<RenamingView> {
        let open = self.strip.renaming.as_ref()?;
        let mut tabs = self.output.tabs.iter();
        Some(RenamingView {
            tab: tabs.position(|tab| open.is_of(tab.id))?,
            text: open.field.text().into(),
            selected: open.field.is_selected(),
        })
    }

    /// Accepts what the field has; `true` if it was open.
    pub(super) fn finish_renaming(&mut self) -> bool {
        let Some(open) = self.strip.renaming.take() else {
            return false;
        };
        let mut tabs = self.output.tabs.iter_mut();
        if let Some(tab) = tabs.find(|tab| open.is_of(tab.id)) {
            match open.field.accept() {
                Renamed::Keep => {}
                Renamed::Automatic => tab.name = None,
                Renamed::Named(name) => tab.name = Some(name),
            }
        }
        true
    }

    /// Whether what the interface asks leaves the field and accepts it. The
    /// mouse only moving does not, nor a press on the tab being renamed.
    pub(super) fn leaves_the_field(&self, action: Action) -> bool {
        match action {
            Action::Output(pointer) => pointer.pressed || pointer.right_click,
            Action::SelectTab(index) | Action::RenameTab(index) => {
                self.renaming_view().is_some_and(|open| open.tab != index)
            }
            _ => true,
        }
    }

    /// While the field is open every key is its own: `Enter` accepts and
    /// `Esc` leaves the name as it was.
    pub(super) fn key_on_renaming(&mut self, input: &KeyInput) -> Option<Vec<WindowCommand>> {
        let open = self.strip.renaming.as_mut()?;
        match input.key {
            Some(NamedKey::Escape) => self.strip.renaming = None,
            Some(NamedKey::Enter) => {
                self.finish_renaming();
            }
            Some(NamedKey::Backspace) => open.field.delete(),
            Some(_) => return Some(Vec::new()),
            None => open.field.write(input.text.as_deref().unwrap_or_default()),
        }
        Some(redraw_if(true))
    }

    pub(super) fn paste_in_name(&mut self, text: &str) -> Vec<WindowCommand> {
        let Some(open) = self.strip.renaming.as_mut() else {
            return Vec::new();
        };
        open.field.paste(text);
        redraw_if(true)
    }
}
