//! The blocks of the window: where each one in view is, which one is chosen
//! and copying what its command wrote.

use imperifex_domain::blocks::{duration, output, room, seen, SeenBlock};
use imperifex_domain::i18n::Text;
use imperifex_domain::row_gaps::RowGaps;
use imperifex_domain::scale::Space;
use imperifex_domain::view::{BlockView, CommandRow, RanView};

use super::output::Layout;
use super::Core;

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
                selected: self.chosen_block == Some(block.id),
            }
        };
        seen(terminal, first, rows).into_iter().map(view).collect()
    }

    /// Chooses a block, or lets go of it if it was the one chosen.
    pub(super) fn choose_block(&mut self, id: u32) {
        self.chosen_block = (self.chosen_block != Some(id)).then_some(id);
    }

    /// Copies what the command of a block wrote, and says so; `true` if it did.
    pub(super) fn copy_block(&mut self, id: u32) -> bool {
        let found = self.output.tab().and_then(|tab| output(tab.terminal(), id));
        // Windows programs expect both characters at each line's end.
        let copied = found.is_some_and(|text| self.copy(&text.replace('\n', "\r\n")));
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
