//! The blocks of the window: where each one in view is, which one is chosen
//! and copying what its command wrote.

use imperifex_domain::blocks::{chosen, duration, output, room, seen, SeenBlock};
use imperifex_domain::i18n::Text;
use imperifex_domain::input::{KeyInput, NamedKey};
use imperifex_domain::row_gaps::RowGaps;
use imperifex_domain::scale::Space;
use imperifex_domain::view::{BlockView, CommandRow, Keys, RanView};

use super::output::Layout;
use super::{redraw_if, Core, WindowCommand};

impl Core {
    /// The blocks in view, from the top down; none without the integration or
    /// with a program on the whole screen.
    pub(super) fn block_views(&self) -> Vec<BlockView> {
        let Some(tab) = self.output.tab().filter(|tab| tab.integrated()) else {
            return Vec::new();
        };
        let terminal = tab.terminal();
        let (Some(layout), Some(cell)) = (self.layout(), self.output.cell()) else {
            return Vec::new();
        };
        if terminal.on_alternate_screen() {
            return Vec::new();
        }
        let Layout {
            area, first, gaps, ..
        } = layout;
        let tall = cell.height.max(1);
        let rows = gaps.rows_in(area.height, tall);
        let down = |pixels: u32| {
            let pixels = i32::try_from(pixels).unwrap_or(i32::MAX);
            area.y.saturating_add(pixels)
        };
        let scale = self.scale;
        let view = |block: SeenBlock| {
            let (top, bottom) = span(&block, &gaps, tall, scale);
            BlockView {
                id: block.id,
                top: down(top),
                height: bottom.saturating_sub(top),
                divided: block.starts_here && block.follows,
                head: head_of(&block, &gaps, tall, scale).map(down),
                command: block.command.map(|(row, columns)| {
                    let written = u32::try_from(columns).unwrap_or(u32::MAX);
                    CommandRow {
                        y: down(gaps.top(row, tall)),
                        height: tall,
                        free: area
                            .width
                            .saturating_sub(written.saturating_mul(cell.width)),
                    }
                }),
                ran: block.ran.map(|ran| RanView {
                    code: ran.code,
                    took: ran.millis.map(|millis| duration(self.language, millis)),
                }),
                facts: self.block_facts(terminal, block.id),
                selected: self.chosen.contains(block.id),
            }
        };
        seen(terminal, first, rows).into_iter().map(view).collect()
    }

    /// A click chose the block `id`: with `Ctrl` it adds it or takes it away,
    /// with `Shift` it takes up to it.
    pub(super) fn choose_block(&mut self, id: u32, keys: Keys) {
        if keys.ctrl {
            self.chosen.toggle(id);
        } else if keys.shift {
            let there = self.ran_blocks();
            self.chosen.reach(id, &there);
        } else {
            self.chosen.click(id);
        }
    }

    fn ran_blocks(&self) -> Vec<u32> {
        let tab = self.output.tab();
        let ran = tab.map(|tab| chosen::ran(tab.terminal()));
        ran.unwrap_or_default()
            .into_iter()
            .map(|(_, id)| id)
            .collect()
    }

    /// `Ctrl` with `Up` or `Down` goes through the blocks, and `Esc` lets go of
    /// them; `None` for any other key.
    pub(super) fn key_on_blocks(&mut self, input: &KeyInput) -> Option<Vec<WindowCommand>> {
        let back = match input.key? {
            NamedKey::Up => true,
            NamedKey::Down => false,
            NamedKey::Escape if !self.chosen.is_empty() => {
                self.chosen.clear();
                return Some(redraw_if(true));
            }
            _ => return None,
        };
        if !input.ctrl || input.alt || input.shift {
            return None;
        }
        let there = self.ran_blocks();
        let had = !self.chosen.is_empty();
        let found = self.chosen.step(back, &there);
        match found {
            Some(id) => self.show_block(id),
            None if had => {
                if let Some(tab) = self.output.tab_mut() {
                    tab.to_screen();
                }
            }
            None => {}
        }
        Some(redraw_if(had || found.is_some()))
    }

    /// Moves the view until the row that says of the block `id` is seen.
    fn show_block(&mut self, id: u32) {
        let Some(tab) = self.output.tab() else {
            return;
        };
        let history = tab.terminal().screen().history_len();
        let ran = chosen::ran(tab.terminal());
        let Some(&(line, _)) = ran.iter().find(|&&(_, found)| found == id) else {
            return;
        };
        let rows = tab.terminal().screen().rows();
        // The row of the screen where it starts; negative, of the history.
        let row = line as isize - history as isize;
        for _ in 0..=rows {
            let views = self.block_views();
            if views
                .iter()
                .any(|view| view.id == id && view.head.is_some())
            {
                return;
            }
            let Some(first) = self.layout().map(|layout| layout.first) else {
                return;
            };
            // At once to where it is, and a row at a time once there.
            let away = first - row;
            let away = i32::try_from(away).unwrap_or(0);
            let step = if away == 0 { 1 } else { away };
            let Some(tab) = self.output.tab_mut() else {
                return;
            };
            if !tab.scroll(step) {
                return;
            }
        }
    }

    /// Copies what the command of a block wrote, and says so; `true` if it did.
    /// Of one of several chosen, what all of them wrote.
    pub(super) fn copy_block(&mut self, id: u32) -> bool {
        let ids: Vec<u32> = if self.chosen.contains(id) {
            self.chosen.ids().collect()
        } else {
            vec![id]
        };
        let Some(tab) = self.output.tab() else {
            return false;
        };
        let wrote = |&id: &u32| output(tab.terminal(), id);
        let found: Vec<String> = ids.iter().filter_map(wrote).collect();
        if found.is_empty() {
            return false;
        }
        // Windows programs expect both characters at each line's end.
        let copied = self.copy(&found.join("\n\n").replace('\n', "\r\n"));
        if copied {
            self.say(Text::OutputCopied);
        }
        copied
    }
}

/// From where to where a block goes, from the top of the output: its rows and,
/// with room between blocks, the room that is its own around them.
fn span(block: &SeenBlock, gaps: &RowGaps, tall: u32, scale: f32) -> (u32, u32) {
    let (from, last) = (block.from, block.to.saturating_sub(1));
    let head = room::head(scale).min(gaps.before(from));
    let over = if block.starts_here { head } else { 0 };
    let under = if *gaps == RowGaps::default() {
        0
    } else {
        room::foot(scale)
    };
    let top = gaps.top(from, tall).saturating_sub(over);
    (top, gaps.top(last, tall) + tall + under)
}

/// The top of the row that says of a block, under its padding: only where the
/// block starts in view and has the room.
fn head_of(block: &SeenBlock, gaps: &RowGaps, tall: u32, scale: f32) -> Option<u32> {
    let head = room::head(scale);
    let (top, _) = span(block, gaps, tall, scale);
    let has_room = block.starts_here && gaps.before(block.from) >= head;
    has_room.then(|| top + Space::Half.px(scale))
}
