//! What the mouse does on the output: it selects text, chooses a block or
//! pastes, and with a program that asked for the mouse, tells it instead
//! (unless `Shift` is held).

mod place;

use std::time::Duration;

use imperifex_domain::input::KeyInput;
use imperifex_domain::log_warn;
use imperifex_domain::mouse_report::{report, Told};
use imperifex_domain::selection::{self, Selection, Stretch, Unit};
use imperifex_domain::terminal::{MouseTracking, Terminal};
use imperifex_domain::view::{Button, Keys, Point, Pointer};

use super::{redraw_if, Core, WindowCommand};
use place::OnGrid;

/// How often the view moves while a selection is dragged past an edge.
const AUTOSCROLL: Duration = Duration::from_millis(50);

/// What the button that is down is doing.
#[derive(Debug, Clone, Copy, Default)]
enum Held {
    #[default]
    Nothing,
    /// Selecting. `click` while it is still only a press that did not move,
    /// which on release chooses the block under it.
    Selecting { at: Point, click: bool },
    /// The program is told of this button.
    Telling(Button),
}

#[derive(Debug, Clone)]
struct Selected {
    selection: Selection,
    /// The size of the screen and whether it was the alternate one: with
    /// another, what was selected is not there.
    screen: (usize, usize, bool),
    /// What it took when the mouse let go of it. A program that writes over it
    /// ends it.
    taken: Option<String>,
}

#[derive(Debug, Default)]
pub(super) struct Pointing {
    held: Held,
    selected: Option<Selected>,
    /// The cell the program was last told of.
    told: Option<(u16, u16)>,
}

fn screen_of(terminal: &Terminal) -> (usize, usize, bool) {
    let screen = terminal.screen();
    (
        screen.columns(),
        screen.rows(),
        terminal.on_alternate_screen(),
    )
}

fn taken(selected: &Selected, terminal: &Terminal) -> Option<String> {
    let screen = terminal.screen();
    let stretch = selected.selection.stretch(screen)?;
    Some(selection::text(screen, stretch))
}

impl Pointing {
    /// Lets go of what is selected; `true` if there was something.
    pub fn unselect(&mut self) -> bool {
        if matches!(self.held, Held::Selecting { .. }) {
            self.held = Held::Nothing;
        }
        self.selected.take().is_some()
    }

    /// The button was let go of without the window seeing it.
    pub fn let_go(&mut self) {
        self.held = Held::Nothing;
    }

    /// After the terminal changed: what was selected is let go of if it is not
    /// there any more.
    pub fn check(&mut self, terminal: &Terminal) {
        let dragging = matches!(self.held, Held::Selecting { .. });
        let gone = self.selected.as_ref().is_some_and(|selected| {
            let changed = || !dragging && selected.taken != taken(selected, terminal);
            selected.screen != screen_of(terminal) || changed()
        });
        if gone {
            self.unselect();
        }
    }

    /// What is selected, its lines counted as rows of the screen.
    pub fn stretch(&self, terminal: &Terminal) -> Option<Stretch> {
        let screen = terminal.screen();
        let stretch = self.selected.as_ref()?.selection.stretch(screen)?;
        let top = i64::try_from(screen.history_added()).unwrap_or(i64::MAX);
        Some(stretch.counted_from(top))
    }
}

impl Core {
    fn tracking(&self) -> MouseTracking {
        self.output
            .tab()
            .map_or(MouseTracking::Off, |tab| tab.terminal().modes.mouse)
    }

    /// Tells the program, if it asked to be told that.
    fn tell(&mut self, told: Told, at: (u16, u16), keys: Keys) {
        self.pointing.told = Some(at);
        let Some(tab) = self.output.tab_mut() else {
            return;
        };
        let Some(sent) = report(told, at, keys, tab.terminal().modes) else {
            return;
        };
        if let Err(error) = tab.send(&sent) {
            log_warn!("the mouse did not reach the shell: {error}");
        }
    }

    /// Gives a press of `button` to the program, if it is its to have.
    fn give_to_program(&mut self, button: Button, at: Point, keys: Keys) -> bool {
        if keys.shift || !self.tracking().is_on() {
            return false;
        }
        let Some(cell) = self.on_grid(at).and_then(OnGrid::cell) else {
            return false;
        };
        self.pointing.held = Held::Telling(button);
        self.tell(Told::Press(button), cell, keys);
        true
    }

    /// What the mouse does where nothing else of the interface is.
    pub(super) fn pointed(&mut self, pointer: Pointer) -> Vec<WindowCommand> {
        let Some(at) = pointer.position else {
            return Vec::new();
        };
        if pointer.pressed {
            self.left_down(at, &pointer)
        } else if pointer.released {
            self.left_up(at, pointer.keys)
        } else if let Some((button, down)) = pointer.other {
            self.other_button(button, down, at, pointer.keys)
        } else {
            self.mouse_moved(at, &pointer)
        }
    }

    fn left_down(&mut self, at: Point, pointer: &Pointer) -> Vec<WindowCommand> {
        if !self.on_output(at) {
            return Vec::new();
        }
        if self.give_to_program(Button::Left, at, pointer.keys) {
            return redraw_if(self.pointing.unselect());
        }
        if self.open_link(at, pointer.keys) {
            return Vec::new();
        }
        self.start_selecting(at, pointer);
        redraw_if(true)
    }

    /// A press selects from there: by words if it is the second in a row, by
    /// lines if the third. With `Shift` it takes what was selected up to there.
    fn start_selecting(&mut self, at: Point, pointer: &Pointer) {
        let (Some(spot), Some(tab)) = (self.spot(at), self.output.tab()) else {
            return;
        };
        let screen = screen_of(tab.terminal());
        let before = self.pointing.selected.take();
        let several = pointer.double_click || pointer.triple_click;
        let click = before.is_none() && !several;
        let selection = match before {
            Some(mut selected) if pointer.keys.shift => {
                selected.selection.reach(spot);
                selected.selection
            }
            _ => {
                let unit = if pointer.triple_click {
                    Unit::Lines
                } else if pointer.double_click {
                    Unit::Words
                } else {
                    Unit::Cells
                };
                Selection::new(spot, unit)
            }
        };
        if several {
            self.chosen.clear();
        }
        self.pointing.selected = Some(Selected {
            selection,
            screen,
            taken: None,
        });
        self.pointing.held = Held::Selecting { at, click };
    }

    fn left_up(&mut self, at: Point, keys: Keys) -> Vec<WindowCommand> {
        match std::mem::take(&mut self.pointing.held) {
            Held::Nothing => Vec::new(),
            Held::Telling(button) => {
                if let Some(cell) = self.on_grid(at).and_then(OnGrid::cell) {
                    self.tell(Told::Release(button), cell, keys);
                }
                Vec::new()
            }
            Held::Selecting { click, .. } => {
                self.end_selecting(at, click, keys);
                redraw_if(true)
            }
        }
    }

    fn end_selecting(&mut self, at: Point, click: bool, keys: Keys) {
        let Some(tab) = self.output.tab() else {
            return;
        };
        let found = self
            .pointing
            .selected
            .as_ref()
            .and_then(|selected| taken(selected, tab.terminal()));
        match (&mut self.pointing.selected, found) {
            (Some(selected), Some(found)) => selected.taken = Some(found),
            _ => {
                self.pointing.selected = None;
                if click {
                    self.click_block(at, keys);
                }
            }
        }
    }

    /// A click on a block that ran something chooses it.
    fn click_block(&mut self, (_, y): Point, keys: Keys) {
        let found = self.block_views().into_iter().find(|block| {
            let from = i64::from(y) - i64::from(block.top);
            (0..i64::from(block.height)).contains(&from)
        });
        let ran = found.filter(|block| block.command.is_some() || block.ran.is_some());
        if let Some(block) = ran {
            self.choose_block(block.id, keys);
        }
    }

    fn other_button(
        &mut self,
        button: Button,
        down: bool,
        at: Point,
        keys: Keys,
    ) -> Vec<WindowCommand> {
        if !down {
            if matches!(self.pointing.held, Held::Telling(held) if held == button) {
                self.pointing.held = Held::Nothing;
                if let Some(cell) = self.on_grid(at).and_then(OnGrid::cell) {
                    self.tell(Told::Release(button), cell, keys);
                }
            }
            return Vec::new();
        }
        if !self.on_output(at) || self.give_to_program(button, at, keys) {
            return Vec::new();
        }
        // As in Windows Terminal: the right button copies what is selected,
        // and with nothing selected pastes.
        match button {
            Button::Right if self.pointing.selected.is_some() => self.copy_selection(),
            Button::Right => self.paste(),
            Button::Left | Button::Middle => Vec::new(),
        }
    }

    fn mouse_moved(&mut self, at: Point, pointer: &Pointer) -> Vec<WindowCommand> {
        match self.pointing.held {
            Held::Selecting { .. } if pointer.held_from.is_none() => self.left_up(at, pointer.keys),
            Held::Selecting { click, .. } => redraw_if(self.drag_to(at, click)),
            Held::Telling(button) => {
                self.tell_move(Some(button), at, pointer.keys);
                Vec::new()
            }
            Held::Nothing => {
                let linked = self.hover_link(at, pointer.keys);
                let free = pointer.held_from.is_none() && !pointer.keys.shift;
                if free && self.tracking() == MouseTracking::Moves && self.on_output(at) {
                    self.tell_move(None, at, pointer.keys);
                }
                redraw_if(linked)
            }
        }
    }

    /// Once for each cell it goes into.
    fn tell_move(&mut self, button: Option<Button>, at: Point, keys: Keys) {
        let cell = self.on_grid(at).and_then(OnGrid::cell);
        if let Some(cell) = cell.filter(|&cell| self.pointing.told != Some(cell)) {
            self.tell(Told::Move(button), cell, keys);
        }
    }

    /// Takes the selection to `at`; `true` if what is taken changed.
    fn drag_to(&mut self, at: Point, click: bool) -> bool {
        let spot = self.spot(at);
        let Some(tab) = self.output.tab() else {
            return false;
        };
        let screen = tab.terminal().screen();
        let (Some(spot), Some(selected)) = (spot, &mut self.pointing.selected) else {
            return false;
        };
        let before = selected.selection.stretch(screen);
        selected.selection.reach(spot);
        let after = selected.selection.stretch(screen);
        // Once it takes something, it is not a click even if it comes back.
        self.pointing.held = Held::Selecting {
            at,
            click: click && after.is_none(),
        };
        before != after
    }

    /// The text under the mouse may have moved: a selection under way follows.
    pub(super) fn follow_selection(&mut self) {
        if let Held::Selecting { at, click } = self.pointing.held {
            self.drag_to(at, click);
        }
    }

    /// Which way the view is to move because a selection is being dragged past
    /// an edge of the output: back in time with `true`.
    fn past_edge(&self) -> Option<bool> {
        let Held::Selecting { at: (_, y), .. } = self.pointing.held else {
            return None;
        };
        let (top, bottom) = self.output_rows()?;
        if y < top {
            Some(true)
        } else {
            (y >= bottom).then_some(false)
        }
    }

    /// How long until [`Core::autoscroll`] has work.
    pub fn autoscrolls_in(&self) -> Option<Duration> {
        self.past_edge().map(|_| AUTOSCROLL)
    }

    /// Moves the view a row toward where the selection is being dragged.
    pub fn autoscroll(&mut self) -> Vec<WindowCommand> {
        let Some(back) = self.past_edge() else {
            return Vec::new();
        };
        let moved = self
            .output
            .tab_mut()
            .is_some_and(|tab| tab.scroll(if back { 1 } else { -1 }));
        if moved {
            self.follow_selection();
        }
        redraw_if(moved)
    }

    /// Copies what is selected and lets go of it.
    pub fn copy_selection(&mut self) -> Vec<WindowCommand> {
        let found = match (&self.pointing.selected, self.output.tab()) {
            (Some(selected), Some(tab)) => taken(selected, tab.terminal()),
            _ => None,
        };
        if let Some(text) = found {
            // Windows programs expect both characters at each line's end.
            let _ = self.copy(&text.replace('\n', "\r\n"));
        }
        redraw_if(self.pointing.unselect())
    }

    /// What a key does to what is selected: `Ctrl`+`C` copies it and `Esc`
    /// lets go of it, and neither goes further. `None` for any other key.
    pub(super) fn key_on_selection(&mut self, input: &KeyInput) -> Option<Vec<WindowCommand>> {
        let tab = self.output.tab()?;
        self.pointing.stretch(tab.terminal())?;
        let interrupts = input.text.as_deref() == Some("\u{3}");
        if interrupts && !input.shift && !input.alt {
            return Some(self.copy_selection());
        }
        let escapes = input.key == Some(imperifex_domain::input::NamedKey::Escape);
        escapes.then(|| redraw_if(self.pointing.unselect()))
    }
}
