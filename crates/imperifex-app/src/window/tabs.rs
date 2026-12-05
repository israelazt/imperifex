//! The tabs of the window: opening them, going from one to another, closing
//! them, which asks first if something runs in one, and the menu of profiles.

use imperifex_domain::blocks::chosen::Chosen;
use imperifex_domain::i18n::{fill, Language, Text};
use imperifex_domain::log_warn;
use imperifex_domain::ports::{Processes, Programs};
use imperifex_domain::processes::started_by;
use imperifex_domain::shell::installed;
use imperifex_domain::shell::tab_name;

use imperifex_domain::view::MenuView;

use super::pointing::Pointing;
use super::renaming::Renaming;
use super::typing::Draft;
use super::{redraw_if, Core, Start, WindowCommand};
use crate::shell_tab::{Opening, ShellTab};

/// What of the window belongs to one tab. While the tab is the one seen, it is
/// in the [`Core`], and here there is an empty one.
#[derive(Default)]
pub(super) struct Aside {
    draft: Draft,
    pointing: Pointing,
    chosen: Chosen,
}

pub(super) struct Tab {
    /// Its number, which no other tab gets.
    pub id: u32,
    pub shell: ShellTab,
    /// The name given by hand, which wins over its program's one (T8.2).
    pub name: Option<String>,
    aside: Aside,
    /// There may be output left to read.
    pub unread: bool,
}

/// What would end something that runs, and was asked for once.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Closing {
    /// The tab with this number, and what runs in it.
    Tab(u32, Vec<String>),
    /// The window, and how many tabs have something running.
    Window(usize),
}

/// A profile of the menu: its name in the settings and the one shown.
type Choice = (&'static str, String);

impl Tab {
    /// What the tab is called.
    pub fn title(&self, language: Language) -> String {
        let chosen = self.name.clone();
        chosen.unwrap_or_else(|| self.shell.title(language))
    }
}

#[derive(Default)]
pub(super) struct Strip {
    /// The field of a tab's name, while it is open.
    pub renaming: Option<Renaming>,
    processes: Option<Box<dyn Processes>>,
    programs: Option<Box<dyn Programs>>,
    /// The menu of profiles, while it is open.
    menu: Option<Vec<Choice>>,
    /// The list of the tabs that do not fit is open.
    listing: bool,
    asked: Option<Closing>,
    /// Why the last tab asked for did not open.
    not_opened: Option<String>,
    /// How many tabs were ever opened.
    opened: u32,
}

impl Strip {
    /// Any other thing done after being asked or told is a no; `true` if there
    /// was something to forget.
    pub fn forget(&mut self) -> bool {
        let asked = self.asked.take().is_some();
        let told = self.not_opened.take().is_some();
        asked || told
    }

    pub fn menu(&self) -> Option<MenuView> {
        if self.listing {
            return Some(MenuView::HiddenTabs);
        }
        let choices = self.menu.as_ref()?;
        let names = choices.iter().map(|(_, name)| name.clone());
        Some(MenuView::Profiles(names.collect()))
    }

    /// What says which shells are installed, if something does.
    pub fn programs(&self) -> Option<&dyn Programs> {
        self.programs.as_deref()
    }

    /// Closes the menu that is open; `true` if one was.
    pub fn close_menu(&mut self) -> bool {
        let listing = std::mem::take(&mut self.listing);
        self.menu.take().is_some() || listing
    }

    /// Opens the list of the tabs that do not fit, or closes it.
    pub fn toggle_list(&mut self) {
        let open = self.listing;
        self.close_menu();
        self.listing = !open;
    }
}

impl Core {
    /// Where to ask what runs in a tab from now on.
    pub fn watch_processes(&mut self, processes: Box<dyn Processes>) {
        self.strip.processes = Some(processes);
    }

    /// Where to ask which shells are installed from now on.
    pub fn use_programs(&mut self, programs: Box<dyn Programs>) {
        self.strip.programs = Some(programs);
    }

    /// What the notice says of the tabs.
    pub(super) fn tab_warning(&self) -> Option<String> {
        match &self.strip.asked {
            Some(Closing::Tab(_, names)) => Some(fill(
                self.language,
                Text::CloseRunning,
                &[&names.join(", ")],
            )),
            Some(Closing::Window(tabs)) => Some(fill(self.language, Text::QuitRunning, &[tabs])),
            None => {
                let why = self.strip.not_opened.as_ref()?;
                Some(fill(self.language, Text::TabNotOpened, &[why]))
            }
        }
    }

    pub(super) fn tab_profiles(&self) -> Vec<String> {
        let tabs = self.output.tabs.iter();
        tabs.map(|tab| tab_name(tab.shell.line(), self.language))
            .collect()
    }

    pub(super) fn tab_titles(&self) -> Vec<String> {
        let tabs = self.output.tabs.iter();
        tabs.map(|tab| tab.title(self.language)).collect()
    }

    /// Opens the window's first shell with the size that fits. Only the first
    /// call after [`Core::fit`] tries. `true` if there is something new to
    /// show.
    pub fn open_shell(&mut self, start: &Start<'_>) -> bool {
        if self.output.size().is_none() || self.output.tried {
            return false;
        }
        self.output.tried = true;
        if let Err(why) = self.open_tab(start, None) {
            self.output.failure = Some(why);
        }
        true
    }

    /// Opens a tab with the shell of the profile `chosen`, or else the one
    /// every new tab opens, and goes to it.
    pub fn new_tab(&mut self, start: &Start<'_>, chosen: Option<&str>) -> Vec<WindowCommand> {
        self.strip.forget();
        self.page.close();
        if let Err(why) = self.open_tab(start, chosen) {
            self.strip.not_opened = Some(why);
        }
        redraw_if(true)
    }

    fn open_tab(&mut self, start: &Start<'_>, chosen: Option<&str>) -> Result<(), String> {
        let size = self.output.size().ok_or("no room yet")?;
        let shell = ShellTab::open(&Opening {
            launcher: start.launcher,
            new_parser: start.new_parser,
            chosen: chosen.or(self.settings.shell.as_deref()),
            size,
            wake: start.wake.clone(),
            integrate: self.settings.shell_integration,
        })?;
        self.finish_renaming();
        // What belongs to the tab seen goes with it before another comes.
        self.swap_aside();
        self.pointing = Pointing::default();
        self.chosen.clear();
        self.pasting.forget();
        self.finding.close();
        self.finding.forget_link();
        self.typing.start(shell.line());
        self.strip.opened += 1;
        self.output.tabs.push(Tab {
            id: self.strip.opened,
            shell,
            name: None,
            aside: Aside::default(),
            unread: false,
        });
        self.output.active = self.output.tabs.len() - 1;
        self.output.failure = None;
        self.output.awaiting_frame = false;
        Ok(())
    }

    /// Changes what the [`Core`] holds of the tab seen with what that tab keeps.
    fn swap_aside(&mut self) {
        let Some(tab) = self.output.tabs.get_mut(self.output.active) else {
            return;
        };
        std::mem::swap(&mut self.pointing, &mut tab.aside.pointing);
        std::mem::swap(&mut self.chosen, &mut tab.aside.chosen);
        self.typing.swap(&mut tab.aside.draft);
    }

    /// Goes to the tab at `index`. `true` if it was another one.
    pub(super) fn switch_to(&mut self, index: usize) -> bool {
        if index == self.output.active || index >= self.output.tabs.len() {
            return false;
        }
        self.finish_renaming();
        self.swap_aside();
        self.output.active = index;
        self.swap_aside();
        self.pasting.forget();
        self.strip.forget();
        // What was being looked for was in the other tab.
        self.finding.close();
        self.finding.forget_link();
        self.show_whole_tab();
        true
    }

    /// The tab seen is another: all of it is to be drawn, and what was selected
    /// in it may not be there any more.
    fn show_whole_tab(&mut self) {
        self.output.awaiting_frame = false;
        if let Some(tab) = self.output.tab_mut() {
            tab.terminal_mut().screen_mut().damage_all();
            self.pointing.let_go();
            self.pointing.check(tab.terminal());
        }
    }

    /// Goes to the tab at the right of this one, or at its left, and around.
    pub fn next_tab(&mut self, back: bool) -> Vec<WindowCommand> {
        let count = self.output.tabs.len();
        if count < 2 {
            return Vec::new();
        }
        let step = if back { count - 1 } else { 1 };
        redraw_if(self.switch_to((self.output.active + step) % count))
    }

    /// Takes the tab at `index` away. Dropping its shell closes its console:
    /// nothing is terminated by us.
    pub(super) fn remove_tab(&mut self, index: usize) {
        let Some(id) = self.output.tabs.get(index).map(|tab| tab.id) else {
            return;
        };
        // A field on a tab that leaves goes with it.
        if matches!(&self.strip.renaming, Some(open) if open.is_of(id)) {
            self.strip.renaming = None;
        }
        let active = self.output.active;
        if index != active {
            self.output.tabs.remove(index);
            self.output.active -= usize::from(index < active);
            return;
        }
        self.output.tabs.remove(index);
        // What the core holds was of the tab that left.
        self.pointing = Pointing::default();
        self.chosen.clear();
        self.typing.swap(&mut Draft::default());
        self.pasting.forget();
        self.output.active = index.min(self.output.tabs.len().saturating_sub(1));
        self.swap_aside();
        self.show_whole_tab();
    }

    /// The programs running in the shell of the tab at `index`. If they cannot
    /// be known, something is taken to be running: asking costs less.
    fn running_in(&self, index: usize) -> Vec<String> {
        let (Some(processes), Some(tab)) = (&self.strip.processes, self.output.tabs.get(index))
        else {
            return Vec::new();
        };
        match processes.list() {
            Ok(listed) => started_by(tab.shell.process_id(), &listed),
            Err(error) => {
                log_warn!("what runs in the tab is not known: {error}");
                vec!["?".into()]
            }
        }
    }

    /// Closes the tab at `index`; the window with it if it was the last one. If
    /// something runs in it, the first time it only says what.
    pub fn close_tab(&mut self, index: usize) -> Vec<WindowCommand> {
        let Some(id) = self.output.tabs.get(index).map(|tab| tab.id) else {
            return Vec::new();
        };
        let running = self.running_in(index);
        let asked = matches!(&self.strip.asked, Some(Closing::Tab(found, _)) if *found == id);
        if !running.is_empty() && !asked {
            self.switch_to(index);
            self.strip.forget();
            self.strip.asked = Some(Closing::Tab(id, running));
            return redraw_if(true);
        }
        self.strip.forget();
        self.remove_tab(index);
        if self.output.tabs.is_empty() {
            return vec![WindowCommand::Close];
        }
        redraw_if(true)
    }

    /// Closes the tab that is seen.
    pub fn close_active_tab(&mut self) -> Vec<WindowCommand> {
        self.close_tab(self.output.active)
    }

    /// Closes the window. If something runs in a tab, the first time it only
    /// says so.
    pub fn quit(&mut self) -> Vec<WindowCommand> {
        let busy = (0..self.output.tabs.len())
            .filter(|&index| !self.running_in(index).is_empty())
            .count();
        let asked = matches!(self.strip.asked, Some(Closing::Window(_)));
        if busy > 0 && !asked {
            self.strip.forget();
            self.strip.asked = Some(Closing::Window(busy));
            return redraw_if(true);
        }
        vec![WindowCommand::Close]
    }

    /// Opens the menu of the profiles that are installed, or closes it.
    pub(super) fn toggle_menu(&mut self) {
        let open = self.strip.menu.is_some();
        self.strip.close_menu();
        if open {
            return;
        }
        let programs = self.strip.programs.as_deref();
        self.strip.menu = Some(installed(programs, self.language));
    }

    /// What asks for a new tab: with the profile at `choice` of the menu, or
    /// the usual one.
    pub(super) fn asked_for_tab(&mut self, choice: Option<usize>) -> Vec<WindowCommand> {
        let menu = self.strip.menu.take();
        let chosen = choice.and_then(|at| menu?.get(at).map(|(id, _)| *id));
        vec![WindowCommand::OpenTab(chosen)]
    }
}
