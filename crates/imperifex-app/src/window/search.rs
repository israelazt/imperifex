//! The search box of the window and the links of the output (T3.6).

use imperifex_domain::input::{KeyInput, NamedKey};
use imperifex_domain::links::{link_at, Link};
use imperifex_domain::log_warn;
use imperifex_domain::ports::LinkOpener;
use imperifex_domain::search::find;
use imperifex_domain::selection::Stretch;
use imperifex_domain::terminal::Terminal;
use imperifex_domain::view::{Keys, Point, SearchView};

use super::output::Layout;
use super::{redraw_if, Core, WindowCommand};

/// What is looked for while the box is open.
#[derive(Debug, Default)]
struct Query {
    text: String,
    /// Which match is shown, counted from the oldest, and how many there are.
    current: Option<(usize, usize)>,
    /// The cells of the one shown.
    shown: Option<Stretch>,
}

#[derive(Default)]
pub(super) struct Finding {
    search: Option<Query>,
    opener: Option<Box<dyn LinkOpener>>,
    /// The link under the mouse while `Ctrl` is held.
    hovered: Option<Link>,
}

impl Finding {
    pub fn is_open(&self) -> bool {
        self.search.is_some()
    }

    /// Closes the box; `true` if it was open.
    pub fn close(&mut self) -> bool {
        self.search.take().is_some()
    }

    /// The match shown, its lines counted as rows of the screen.
    pub fn shown(&self, terminal: &Terminal) -> Option<Stretch> {
        let stretch = self.search.as_ref()?.shown?;
        Some(counted(stretch, terminal))
    }

    pub fn link(&self, terminal: &Terminal) -> Option<Stretch> {
        let at = self.hovered.as_ref()?.at;
        Some(counted(at, terminal))
    }

    /// What was under the mouse may not be there any more.
    pub fn forget_link(&mut self) -> bool {
        self.hovered.take().is_some()
    }
}

fn counted(stretch: Stretch, terminal: &Terminal) -> Stretch {
    let added = terminal.screen().history_added();
    stretch.counted_from(i64::try_from(added).unwrap_or(i64::MAX))
}

/// Which way to go through the matches.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Toward {
    /// To the newest, as when what is looked for changes.
    Newest,
    Older,
    Newer,
}

impl Core {
    /// What opens the links from now on.
    pub fn use_links(&mut self, opener: Box<dyn LinkOpener>) {
        self.finding.opener = Some(opener);
    }

    /// Opens the search box, or closes it if it was open.
    pub fn toggle_search(&mut self) -> Vec<WindowCommand> {
        self.finish_renaming();
        if self.finding.close() {
            return redraw_if(true);
        }
        if self.page.is_open() || self.output.tab().is_none() {
            return Vec::new();
        }
        self.strip.close_menu();
        self.pointing.unselect();
        self.finding.search = Some(Query::default());
        redraw_if(true)
    }

    pub(super) fn search_view(&self) -> Option<SearchView> {
        let query = self.finding.search.as_ref()?;
        Some(SearchView {
            query: query.text.clone(),
            found: query.current.map(|(at, count)| (at + 1, count)),
        })
    }

    /// While the box is open, what is typed is what is looked for. `Enter` and
    /// `↑` go to an older match, `Shift`+`Enter` and `↓` to a newer one, and
    /// `Esc` closes it.
    pub(super) fn key_on_search(&mut self, input: &KeyInput) -> Option<Vec<WindowCommand>> {
        let query = self.finding.search.as_mut()?;
        Some(match input.key {
            Some(NamedKey::Escape) => redraw_if(self.finding.close()),
            Some(NamedKey::Enter) if input.shift => self.go_to_match(Toward::Newer),
            Some(NamedKey::Enter | NamedKey::Up) => self.go_to_match(Toward::Older),
            Some(NamedKey::Down) => self.go_to_match(Toward::Newer),
            Some(NamedKey::Backspace) => {
                query.text.pop();
                self.go_to_match(Toward::Newest)
            }
            Some(_) => Vec::new(),
            None => {
                let text = input.text.as_deref().unwrap_or_default();
                if text.is_empty() || text.chars().any(char::is_control) {
                    return Some(Vec::new());
                }
                query.text.push_str(text);
                self.go_to_match(Toward::Newest)
            }
        })
    }

    /// Writes a paste in the box: its first line.
    pub(super) fn paste_in_search(&mut self, text: &str) -> Vec<WindowCommand> {
        let Some(query) = self.finding.search.as_mut() else {
            return Vec::new();
        };
        let line = text.lines().next().unwrap_or_default();
        query.text.extend(line.chars().filter(|c| !c.is_control()));
        self.go_to_match(Toward::Newest)
    }

    /// Looks again, since output may have arrived, and shows the match that
    /// way from the one shown, going around.
    pub(super) fn go_to_match(&mut self, toward: Toward) -> Vec<WindowCommand> {
        let (Some(query), Some(tab)) = (&mut self.finding.search, self.output.tab()) else {
            return Vec::new();
        };
        let found = find(tab.terminal().screen(), &query.text);
        let count = found.len();
        let at = match (toward, query.shown) {
            _ if count == 0 => None,
            (Toward::Newest, _) | (_, None) => Some(count - 1),
            (Toward::Older, Some(shown)) => {
                let older = found.iter().rposition(|one| one.from < shown.from);
                Some(older.unwrap_or(count - 1))
            }
            (Toward::Newer, Some(shown)) => {
                let newer = found.iter().position(|one| one.from > shown.from);
                Some(newer.unwrap_or(0))
            }
        };
        query.current = at.map(|at| (at, count));
        query.shown = at.and_then(|at| found.get(at).copied());
        self.bring_into_view();
        redraw_if(true)
    }

    /// Moves the view so that the match shown is in it, about the middle.
    fn bring_into_view(&mut self) {
        let Some(tab) = self.output.tab() else { return };
        let Some(stretch) = self.finding.shown(tab.terminal()) else {
            return;
        };
        let (Some(Layout { area, first, .. }), Some(cell)) = (self.layout(), self.output.cell())
        else {
            return;
        };
        let rows = i64::from(area.height / cell.height.max(1));
        let (row, first) = (stretch.from.0, first as i64);
        // A row at either end may be under the box: it is not enough there.
        if row > first && row < first + rows - 1 {
            return;
        }
        let back = i32::try_from(first - (row - rows / 2)).unwrap_or(0);
        if let Some(tab) = self.output.tab_mut() {
            tab.scroll(back);
        }
    }

    /// The link at a place of the window.
    fn link_under(&self, at: Point) -> Option<Link> {
        if !self.on_output(at) {
            return None;
        }
        let spot = self.spot(at)?;
        link_at(self.output.tab()?.terminal().screen(), spot)
    }

    /// With `Ctrl` held, the link under the mouse is shown; `true` if which one
    /// changed.
    pub(super) fn hover_link(&mut self, at: Point, keys: Keys) -> bool {
        let found = keys.ctrl.then(|| self.link_under(at)).flatten();
        let changed = found != self.finding.hovered;
        self.finding.hovered = found;
        changed
    }

    /// `Ctrl` with a click on a link opens it; `true` if there was one.
    pub(super) fn open_link(&mut self, at: Point, keys: Keys) -> bool {
        let Some(link) = keys.ctrl.then(|| self.link_under(at)).flatten() else {
            return false;
        };
        if let Some(opener) = &self.finding.opener {
            if let Err(error) = opener.open(&link.address) {
                log_warn!("the link was not opened: {error}");
            }
        }
        true
    }

    /// Whether the mouse is on a link that a click would open.
    pub(super) fn is_on_link(&self) -> bool {
        self.finding.hovered.is_some()
    }
}
