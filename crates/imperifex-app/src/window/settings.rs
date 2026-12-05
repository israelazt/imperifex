//! The settings screen of the window: while it is open the keys are its own,
//! and each change takes effect at once and is saved.

use imperifex_domain::i18n::{fill, resolve_language, Text};
use imperifex_domain::input::{KeyInput, NamedKey};
use imperifex_domain::log_warn;
use imperifex_domain::settings_page::{Choices, Field};
use imperifex_domain::shell::installed;
use imperifex_domain::view::{SettingRow, SettingsView};
use imperifex_domain::zoom::Zoom;

use super::system::current_theme;
use super::{redraw_if, Core, WindowCommand};
use crate::settings::SettingsService;

/// The screen while it is open.
#[derive(Debug, Default)]
struct Open {
    /// The row the keys change.
    row: usize,
    choices: Choices,
}

#[derive(Default)]
pub(super) struct Page {
    open: Option<Open>,
    /// Where the changes are written.
    store: Option<SettingsService>,
    /// The families offered, those installed.
    fonts: Vec<String>,
    /// What the system speaks, for the choice of the system's language.
    locale: Option<String>,
    /// Why the last change was not saved.
    not_saved: Option<String>,
}

impl Page {
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Closes the screen; `true` if it was open.
    pub fn close(&mut self) -> bool {
        self.open.take().is_some()
    }
}

impl Core {
    /// Where the settings changed in the window are written from now on.
    pub fn keep_settings(&mut self, store: SettingsService) {
        self.page.store = Some(store);
    }

    /// The monospaced families that can be chosen, and the system's language.
    pub fn offer(&mut self, fonts: Vec<String>, locale: Option<String>) {
        self.page.fonts = fonts;
        self.page.locale = locale;
    }

    /// The family of the grid's letters.
    pub fn font_family(&self) -> &str {
        &self.settings.font.family
    }

    pub fn open_settings(&mut self) -> Vec<WindowCommand> {
        self.finish_renaming();
        self.strip.close_menu();
        self.strip.forget();
        self.pasting.forget();
        self.pointing.unselect();
        self.finding.close();
        let programs = self.strip.programs();
        let shells = installed(programs, self.language)
            .into_iter()
            .map(|(id, name)| (id.to_string(), name))
            .collect();
        self.page.not_saved = None;
        self.page.open = Some(Open {
            row: 0,
            choices: Choices {
                fonts: self.page.fonts.clone(),
                shells,
            },
        });
        redraw_if(true)
    }

    pub(super) fn settings_view(&self) -> Option<SettingsView> {
        let open = self.page.open.as_ref()?;
        let rows = Field::ALL
            .into_iter()
            .map(|field| SettingRow {
                label: field.label(self.language).into(),
                value: field.value(&self.settings, &open.choices, self.language),
            })
            .collect();
        let warning = self.page.not_saved.as_ref();
        Some(SettingsView {
            rows,
            chosen: open.row,
            warning: warning.map(|why| fill(self.language, Text::SettingsNotSaved, &[why])),
            version: fill(self.language, Text::Version, &[&env!("CARGO_PKG_VERSION")]),
        })
    }

    /// Changes the setting of the row `row`, one way or the other.
    pub(super) fn change_setting(&mut self, row: usize, forward: bool) -> Vec<WindowCommand> {
        let (Some(open), Some(&field)) = (&mut self.page.open, Field::ALL.get(row)) else {
            return Vec::new();
        };
        open.row = row;
        let before = self.settings.clone();
        self.settings = field.change(&before, &open.choices, forward);
        self.apply_settings(field);
        self.save_settings();
        let mut commands = redraw_if(true);
        if self.settings.font.family != before.font.family {
            commands.push(WindowCommand::ChangeFont);
        }
        commands
    }

    /// What of a change takes effect right away; the rest is read when it is
    /// used.
    fn apply_settings(&mut self, changed: Field) {
        match changed {
            Field::Theme => {
                self.theme = current_theme(&self.settings, self.appearance.as_ref());
            }
            Field::Language => {
                let locale = self.page.locale.as_deref();
                self.language = resolve_language(self.settings.language, locale);
                // Its names are in the language that was.
                let programs = self.strip.programs();
                let shells = installed(programs, self.language);
                if let Some(open) = &mut self.page.open {
                    open.choices.shells = shells
                        .into_iter()
                        .map(|(id, name)| (id.to_string(), name))
                        .collect();
                }
            }
            Field::Editor => self.typing.on = self.settings.command_editor,
            // The size chosen here is the one wanted, zoomed or not.
            Field::FontSize => self.zoom = Zoom::default(),
            Field::Font | Field::Shell | Field::LineHeight => {}
            Field::Contrast | Field::Integration | Field::Changes => {}
        }
    }

    fn save_settings(&mut self) {
        let Some(store) = &mut self.page.store else {
            return;
        };
        self.page.not_saved = store.save(self.settings.clone()).err();
        if let Some(error) = &self.page.not_saved {
            log_warn!("the settings were not saved: {error}");
        }
    }

    /// While the screen is open every key is its own: the arrows choose a row
    /// and change it, and `Esc` closes it.
    pub(super) fn key_on_settings(&mut self, input: &KeyInput) -> Option<Vec<WindowCommand>> {
        let open = self.page.open.as_mut()?;
        let rows = Field::ALL.len();
        let row = open.row;
        Some(match input.key {
            Some(NamedKey::Escape) => redraw_if(self.page.close()),
            Some(NamedKey::Up) => {
                open.row = (row + rows - 1) % rows;
                redraw_if(true)
            }
            Some(NamedKey::Down | NamedKey::Tab) => {
                open.row = (row + 1) % rows;
                redraw_if(true)
            }
            Some(NamedKey::Left) => self.change_setting(row, false),
            Some(NamedKey::Right | NamedKey::Enter) => self.change_setting(row, true),
            _ => Vec::new(),
        })
    }
}
