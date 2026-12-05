//! The state of the window while it is open: what the interface is shown, and
//! what the program is asked to do with the real window.

mod blocks;
mod changes;
mod clipboard;
mod completion;
mod facts;
mod focus;
mod notices;
mod output;
mod perform;
mod pointing;
mod renaming;
mod search;
mod settings;
mod system;
mod tabs;
mod typing;
mod zoom;

use imperifex_domain::blocks::chosen::Chosen;
use imperifex_domain::draw::DrawList;
use imperifex_domain::i18n::{text, Language, Text};
use imperifex_domain::ports::SystemAppearance;
use imperifex_domain::settings::Settings;
use imperifex_domain::theme::Theme;
use imperifex_domain::view::{Action, Edge, Focus, Model};
use imperifex_domain::zoom::Zoom;
use system::{current_theme, Looks};

pub use output::Start;

/// What the program does with the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowCommand {
    Minimize,
    SetMaximized(bool),
    Close,
    /// Move it with the mouse.
    Drag,
    /// Change its size from that edge, with the mouse.
    Resize(Edge),
    /// The window's menu that the system draws, where the mouse is.
    ShowSystemMenu,
    /// What is shown is out of date.
    Redraw,
    /// Open a tab with the shell of this profile, or the usual one: then
    /// [`Core::new_tab`] is to be asked.
    OpenTab(Option<&'static str>),
    /// The grid's letters are of another family: [`Core::font_family`].
    ChangeFont,
}

pub struct Core {
    settings: Settings,
    appearance: Box<dyn SystemAppearance>,
    theme: Theme,
    looks: Looks,
    language: Language,
    /// Width and height in physical pixels.
    size: (u32, u32),
    scale: f32,
    maximized: bool,
    focused: bool,
    /// What was last drawn.
    shown: Option<DrawList>,
    output: output::Output,
    typing: typing::Typing,
    pasting: clipboard::Pasting,
    facts: facts::Facts,
    focus: Focus,
    notices: notices::Notices,
    /// The block of the output the user chose.
    chosen: Chosen,
    changes: changes::Changes,
    pointing: pointing::Pointing,
    strip: tabs::Strip,
    page: settings::Page,
    finding: search::Finding,
    zoom: Zoom,
}

impl Core {
    /// The window starts with no size: the program says it with
    /// [`Core::resized`] and [`Core::set_scale`] before the first frame.
    pub fn new(
        settings: Settings,
        language: Language,
        appearance: Box<dyn SystemAppearance>,
    ) -> Self {
        let theme = current_theme(&settings, appearance.as_ref());
        let looks = Looks::of(appearance.as_ref(), Looks::default());
        let typing = typing::Typing::new(settings.command_editor);
        Self {
            pasting: clipboard::Pasting::default(),
            facts: facts::Facts::default(),
            focus: Focus::default(),
            notices: notices::Notices::default(),
            chosen: Chosen::default(),
            changes: changes::Changes::default(),
            pointing: pointing::Pointing::default(),
            strip: tabs::Strip::default(),
            page: settings::Page::default(),
            finding: search::Finding::default(),
            zoom: Zoom::default(),
            typing,
            settings,
            appearance,
            theme,
            looks,
            language,
            size: (0, 0),
            scale: 1.0,
            maximized: false,
            focused: true,
            shown: None,
            output: output::Output::default(),
        }
    }

    pub fn model(&self) -> Model {
        Model {
            title: text(self.language, Text::AppName).into(),
            tabs: self.tab_titles(),
            tab_profiles: self.tab_profiles(),
            active_tab: self.output.active,
            renaming: self.renaming_view(),
            menu: self.strip.menu(),
            focus: self.focus,
            settings: self.settings_view(),
            search: self.search_view(),
            on_link: self.is_on_link(),
            language: self.language,
            palette: self.palette(),
            scale: self.scale,
            window: self.size,
            maximized: self.maximized,
            focused: self.focused,
            full_screen: self
                .output
                .tab()
                .is_some_and(|tab| tab.terminal().on_alternate_screen()),
            reduced_motion: self.looks.still,
            high_contrast: self.looks.contrast.is_some(),
            notice: self.notice(),
            editor: self.editor_view().filter(|_| !self.page.is_open()),
            toast: self.toast(),
            blocks: if self.page.is_open() {
                Vec::new()
            } else {
                self.block_views()
            },
        }
    }

    /// What is told inside the window.
    fn notice(&self) -> Vec<String> {
        let Some(why) = self.output.failure() else {
            return Vec::new();
        };
        let said = text(self.language, Text::ShellNotStarted);
        vec![said.into(), why.into()]
    }

    pub fn resized(&mut self, size: (u32, u32), maximized: bool) {
        self.size = size;
        self.maximized = maximized;
    }

    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale;
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
        if !focused {
            self.pointing.let_go();
        }
    }

    /// What the user asked through the interface, as orders for the window.
    pub fn apply(&mut self, action: Action) -> Vec<WindowCommand> {
        let left = self.leave_header(&action);
        let accepted = self.leaves_the_field(action) && self.finish_renaming();
        let mut commands = match self.of_the_real_window(action) {
            Some(command) => vec![command],
            None => self.of_the_core(action),
        };
        if (accepted || left) && commands.is_empty() {
            commands = redraw_if(true);
        }
        commands
    }

    /// What of the interface only the real window can do.
    fn of_the_real_window(&self, action: Action) -> Option<WindowCommand> {
        Some(match action {
            Action::Minimize => WindowCommand::Minimize,
            Action::ToggleMaximize => WindowCommand::SetMaximized(!self.maximized),
            Action::Drag => WindowCommand::Drag,
            Action::Resize(edge) => WindowCommand::Resize(edge),
            Action::SystemMenu => WindowCommand::ShowSystemMenu,
            _ => return None,
        })
    }

    fn of_the_core(&mut self, action: Action) -> Vec<WindowCommand> {
        match action {
            Action::PlaceCursor { line, column } => {
                self.typing.place_cursor(line, column);
                redraw_if(true)
            }
            // The output is under the settings screen.
            Action::Output(pointer) if !self.page.is_open() => self.pointed(pointer),
            Action::CopyBlock(id) => redraw_if(self.copy_block(id)),
            Action::RepeatBlock(id) => self.repeat_block(id),
            Action::SearchOlder => self.go_to_match(search::Toward::Older),
            Action::SearchNewer => self.go_to_match(search::Toward::Newer),
            Action::CloseSearch => redraw_if(self.finding.close()),
            Action::OpenSettings => self.open_settings(),
            Action::CloseSettings => redraw_if(self.page.close()),
            Action::ChangeSetting { row, forward } => self.change_setting(row, forward),
            Action::SelectTab(index) => {
                let closed = self.strip.close_menu() | self.page.close();
                redraw_if(self.switch_to(index) || closed)
            }
            Action::RenameTab(index) => self.start_renaming(index),
            Action::CloseTab(index) => {
                self.strip.close_menu();
                self.close_tab(index)
            }
            Action::NewTab(choice) => self.asked_for_tab(choice),
            Action::ToggleMenu => {
                self.toggle_menu();
                redraw_if(true)
            }
            Action::ToggleHiddenTabs => {
                self.strip.toggle_list();
                redraw_if(true)
            }
            Action::Close => self.quit(),
            // A press on the search box stays there; the rest are the real
            // window's, or the output under the settings screen.
            _ => Vec::new(),
        }
    }

    /// Whether `list` differs from what the window shows: only then is there a
    /// reason to draw (T-D6).
    pub fn is_news(&self, list: &DrawList) -> bool {
        self.shown.as_ref() != Some(list)
    }

    /// `list` is now on the window.
    pub fn was_shown(&mut self, list: DrawList) {
        self.output.was_shown();
        self.shown = Some(list);
    }
}

fn redraw_if(changed: bool) -> Vec<WindowCommand> {
    if changed {
        vec![WindowCommand::Redraw]
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests;
