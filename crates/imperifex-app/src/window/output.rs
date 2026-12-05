//! The shell of the window: when it is opened, when its output is read and what
//! of it is drawn, and where.

use std::time::Duration;

use imperifex_domain::draw::Rect;
use imperifex_domain::font::{pixels_of_points, CellSize};
use imperifex_domain::grid::{Damage, Mark};
use imperifex_domain::log_warn;
use imperifex_domain::picture::TerminalPicture;
use imperifex_domain::ports::{Clock, PtyLauncher, SequenceParser, Wake};
use imperifex_domain::row_gaps::{Anchor, RowGaps};
use imperifex_domain::shell_state::ShellState;
use imperifex_domain::space::Space;
use imperifex_domain::view::Point;

use super::tabs::Tab;
use super::{redraw_if, Core, WindowCommand};
use crate::shell_tab::ShellTab;

/// What opening the window's shell needs from the program.
pub struct Start<'a> {
    pub launcher: &'a dyn PtyLauncher,
    pub new_parser: &'a dyn Fn() -> Box<dyn SequenceParser>,
    /// Called when there is something to read: then [`Core::read_output`] is
    /// to be asked.
    pub wake: Wake,
}

#[derive(Debug, Clone, Copy)]
struct Place {
    /// All the room of the output: the console is as large as it.
    full: Rect,
    /// What of it is left for the grid, less with the editor under it.
    seen: Rect,
    cell: CellSize,
}

/// What of the terminal is drawn, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Layout {
    pub area: Rect,
    /// The row of the screen at the top of the area: negative, of the history.
    pub first: isize,
    /// How much further than the history the view can be moved back.
    hidden: usize,
    /// The room left between blocks.
    pub gaps: RowGaps,
}

#[derive(Default)]
pub(super) struct Output {
    /// From the left.
    pub tabs: Vec<Tab>,
    /// Which one is seen.
    pub active: usize,
    /// The first shell was asked for.
    pub tried: bool,
    /// Why no shell started, while there is no tab.
    pub failure: Option<String>,
    /// Where the grid goes and the size of its cells, as last drawn.
    place: Option<Place>,
    /// Output asked for a frame that is not on the window yet. Until it is, no
    /// more of the tab seen is read: a program that does not stop writing would
    /// leave the window no turn to draw.
    pub awaiting_frame: bool,
}

impl Output {
    pub fn tab(&self) -> Option<&ShellTab> {
        self.tabs.get(self.active).map(|tab| &tab.shell)
    }

    pub(super) fn tab_mut(&mut self) -> Option<&mut ShellTab> {
        self.tabs.get_mut(self.active).map(|tab| &mut tab.shell)
    }

    pub fn failure(&self) -> Option<&str> {
        self.failure.as_deref()
    }

    pub fn was_shown(&mut self) {
        self.awaiting_frame = false;
    }

    /// The cell of the grid at a place of the window, or the closest one.
    fn cell_at(&self, (x, y): Point) -> Option<(u16, u16)> {
        let Place {
            full: area, cell, ..
        } = self.place?;
        let (columns, rows) = self.size()?;
        let along = |at: i32, start: i32, side: u32, count: u16| {
            let from = i64::from(at) - i64::from(start);
            let whole = from / i64::from(side.max(1));
            u16::try_from(whole.clamp(0, i64::from(count) - 1)).unwrap_or(0)
        };
        Some((
            along(x, area.x, cell.width, columns),
            along(y, area.y, cell.height, rows),
        ))
    }

    /// Where the room of the output starts, as last drawn.
    pub fn top(&self) -> Option<i32> {
        Some(self.place?.full.y)
    }

    /// The size of the grid's cells, as last drawn.
    pub fn cell(&self) -> Option<CellSize> {
        Some(self.place?.cell)
    }

    /// Columns and rows that fit where the grid goes.
    pub fn size(&self) -> Option<(u16, u16)> {
        let Place { full, cell, .. } = self.place?;
        Some(cell.fit(full.width, full.height))
    }
}

impl Core {
    /// The output has all of `full`, and of it the grid now goes in `seen`,
    /// with cells of `cell`.
    pub fn fit(&mut self, full: Rect, seen: Rect, cell: CellSize, now: Duration) {
        self.output.place = Some(Place { full, seen, cell });
        if let Some(size) = self.output.size() {
            for tab in &mut self.output.tabs {
                tab.shell.room_for(size, now);
            }
        }
    }

    /// With nothing seen, as when minimized, no frame is waited for.
    fn is_visible(&self) -> bool {
        self.size.0 > 0 && self.size.1 > 0
    }

    fn must_wait_for_the_frame(&self) -> bool {
        self.output.awaiting_frame && self.is_visible()
    }

    /// Reads what the shells wrote; of the one seen, not while a frame is
    /// still to be drawn: then it stays for later, and [`Core::has_unread`]
    /// says so after the frame. A shell that ends takes its tab with it, and
    /// the last one the window.
    pub fn read_output(&mut self, clock: &dyn Clock) -> Vec<WindowCommand> {
        let waiting = self.must_wait_for_the_frame();
        let active = self.output.active;
        self.facts.now = clock.monotonic();
        let mut redraw = false;
        let mut ended = Vec::new();
        for (index, tab) in self.output.tabs.iter_mut().enumerate() {
            if index == active && waiting {
                tab.unread = true;
                continue;
            }
            let read = tab.shell.read(clock);
            tab.unread = read.more && !read.ended;
            self.facts.stamp(tab.shell.terminal_mut());
            if index == active {
                self.pointing.check(tab.shell.terminal());
                if read.redraw {
                    self.finding.forget_link();
                }
                redraw |= read.redraw;
            }
            // Its title is in sight whichever tab is seen.
            redraw |= read.renamed;
            if read.ended {
                ended.push(tab.id);
            }
        }
        for id in ended {
            let index = self.output.tabs.iter().position(|tab| tab.id == id);
            if let Some(index) = index {
                self.remove_tab(index);
                redraw = true;
            }
            if self.output.tabs.is_empty() {
                return vec![WindowCommand::Close];
            }
        }
        if !redraw {
            return Vec::new();
        }
        self.output.awaiting_frame = true;
        vec![WindowCommand::Redraw]
    }

    /// Whether [`Core::read_output`] is to be asked again without waiting for
    /// the shells.
    pub fn has_unread(&self) -> bool {
        let waiting = self.must_wait_for_the_frame();
        let mut tabs = self.output.tabs.iter().enumerate();
        tabs.any(|(index, tab)| tab.unread && !(waiting && index == self.output.active))
    }

    /// The frame could not be drawn: the output is not held back for it.
    pub fn not_shown(&mut self) {
        self.output.awaiting_frame = false;
    }

    /// Gives the shells their new size once it has stayed the same long
    /// enough.
    pub fn settle_size(&mut self, now: Duration) -> Vec<WindowCommand> {
        let mut changed = false;
        for tab in &mut self.output.tabs {
            changed |= tab.shell.resize_if_settled(now);
        }
        if let (true, Some(tab)) = (changed, self.output.tab()) {
            self.pointing.check(tab.terminal());
        }
        redraw_if(changed)
    }

    /// How long from `now` until [`Core::settle_size`] has work.
    pub fn settles_in(&self, now: Duration) -> Option<Duration> {
        let tabs = self.output.tabs.iter();
        tabs.filter_map(|tab| tab.shell.resize_in(now)).min()
    }

    /// The wheel turned `notches`, up when positive, with the mouse at `at`.
    /// With `Ctrl` it zooms, unless the program asked for the mouse.
    pub fn wheel(&mut self, notches: f32, at: Point, ctrl: bool) -> Vec<WindowCommand> {
        if self.page.is_open() {
            return Vec::new();
        }
        let Some(cell) = self.output.cell_at(at) else {
            return Vec::new();
        };
        let Some(tab) = self.output.tab_mut() else {
            return Vec::new();
        };
        if ctrl && !tab.terminal().modes.mouse.is_on() {
            return self.zoom_by_wheel(notches);
        }
        let moved = tab.wheel(notches, cell).unwrap_or_else(|error| {
            log_warn!("the wheel did not reach the shell: {error}");
            false
        });
        if moved {
            self.follow_selection();
        }
        redraw_if(moved)
    }

    /// Moves the view a screen back in the history, or forward.
    pub fn page_view(&mut self, back: bool) -> Vec<WindowCommand> {
        let moved = self.output.tab_mut().is_some_and(|tab| tab.page(back));
        redraw_if(moved)
    }

    /// What of the terminal is drawn. With the editor in use the output is
    /// anchored at the bottom (T-D22): what is over the prompt ends where the
    /// room does, and while a command runs, so does what it wrote.
    pub(super) fn layout(&self) -> Option<Layout> {
        let Place { full, seen, cell } = self.output.place?;
        let tab = self.output.tab()?;
        let terminal = tab.terminal();
        let anchored = self.typing.on
            && tab.integrated()
            && terminal.shell != ShellState::Unknown
            && !terminal.on_alternate_screen();
        if !anchored {
            let back = isize::try_from(tab.back()).unwrap_or(isize::MAX);
            return Some(Layout {
                area: full,
                first: -back,
                hidden: 0,
                gaps: RowGaps::default(),
            });
        }
        let screen = terminal.screen();
        // The prompt's rows are not drawn while the editor shows it.
        let end = match self.typing.prompt(tab) {
            Some(prompt) => (screen.cursor().row + 1).saturating_sub(prompt.len()),
            None => screen.used_rows(),
        };
        let history = screen.history_len();
        let found = Anchor {
            oldest: -isize::try_from(history).unwrap_or(isize::MAX),
            end: isize::try_from(end).unwrap_or(isize::MAX),
            back: tab.back(),
            room: seen.height,
            tall: cell.height.max(1),
            // The same over and under the line that goes between two blocks.
            gap: 2 * Space::S.px(self.scale),
            most: screen.rows(),
        }
        .rows(&|row| {
            let line = history.checked_add_signed(row);
            let mark = line.and_then(|line| screen.mark_of(line));
            matches!(mark, Some(Mark::Prompt { .. }))
        });
        let under = seen.height.saturating_sub(found.height);
        Some(Layout {
            area: Rect {
                y: seen.y.saturating_add(i32::try_from(under).unwrap_or(0)),
                height: found.height,
                ..seen
            },
            first: found.first,
            hidden: found.hidden,
            gaps: found.gaps,
        })
    }

    /// The rows that changed since the last call, to draw them: it forgets
    /// them, so it is asked only right before drawing.
    pub fn take_damage(&mut self) -> Damage {
        let hidden = self.layout().map_or(0, |layout| layout.hidden);
        match self.output.tab_mut() {
            Some(tab) => {
                tab.hide(hidden);
                tab.terminal_mut().screen_mut().take_damage()
            }
            None => Damage::default(),
        }
    }

    /// What the renderer draws of the terminal, if there is one.
    pub fn picture<'a>(&'a self, damage: &'a Damage) -> Option<TerminalPicture<'a>> {
        // The settings screen takes the output's place.
        if self.page.is_open() {
            return None;
        }
        let cell = self.output.place?.cell;
        let Layout {
            area, first, gaps, ..
        } = self.layout()?;
        let terminal = self.output.tab()?.terminal();
        // The match of a search is shown as what is selected.
        let selected = self
            .finding
            .shown(terminal)
            .or_else(|| self.pointing.stretch(terminal));
        Some(TerminalPicture {
            terminal,
            selected,
            link: self.finding.link(terminal),
            damage,
            first,
            gaps,
            area,
            palette: self.palette(),
            adjust_contrast: self.settings.adjust_contrast || self.looks.contrast.is_some(),
            cell,
            letters: pixels_of_points(self.font_points(), self.scale),
            // One logical pixel; a scale is never negative.
            line: self.scale.round().max(1.0) as u32,
            focused: self.focused,
        })
    }
}
