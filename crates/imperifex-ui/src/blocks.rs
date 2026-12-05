//! The blocks of the output, from the guide's 6.2: over each command a row that
//! says where and when it ran and how it ended; a mark at its left when there is
//! something to point out; and the chosen one on its own background, with what
//! can be done with it. A command that went well is not pointed out.

use imperifex_domain::draw::{DrawList, Rect};
use imperifex_domain::i18n::{fill, text, Text};
use imperifex_domain::ports::TextMeasure;
use imperifex_domain::scale::{Height, Space};
use imperifex_domain::type_style::TextStyle;
use imperifex_domain::view::{Action, BlockView, Model, Point, Pointer};

use crate::parts::button::{Button, Content, Kind, State};
use crate::parts::{block_mark, chip, piece};
use crate::text::Ink;

fn signed(pixels: u32) -> i32 {
    i32::try_from(pixels).unwrap_or(i32::MAX)
}

fn within(value: i32, start: i32, size: u32) -> bool {
    let offset = i64::from(value) - i64::from(start);
    (0..i64::from(size)).contains(&offset)
}

/// The code of a command that failed.
fn failed(block: &BlockView) -> Option<i32> {
    block
        .ran
        .as_ref()
        .map(|ran| ran.code)
        .filter(|&code| code != 0)
}

/// The background of the chosen block, from side to side and not over
/// `ceiling`, and the marks.
pub fn draw_behind(model: &Model, ceiling: i32, into: &mut DrawList) {
    let scale = model.scale;
    let palette = model.palette;
    for block in &model.blocks {
        if block.selected {
            let top = block.top.max(ceiling);
            let hidden = u32::try_from(top - block.top).unwrap_or(0);
            let area = Rect {
                x: 0,
                y: top,
                width: model.window.0,
                height: block.height.saturating_sub(hidden),
            };
            piece(area, palette.selected_block, into);
        }
        let color = if failed(block).is_some() {
            palette.fail_mark
        } else if block.selected || block.facts.running.is_some() {
            palette.accent
        } else {
            continue;
        };
        if let Some(head) = block.head {
            let x = signed(Space::Half.px(scale));
            block_mark(x, head, scale, color, into);
        }
    }
}

/// The row over each command, and the actions of the chosen block.
pub fn draw_heads(
    model: &Model,
    pointer: &Pointer,
    measure: &dyn TextMeasure,
    into: &mut DrawList,
) {
    for block in &model.blocks {
        let Some(head) = block.head else { continue };
        said(model, block, head, measure, into);
        for (area, words, asks) in actions(model, block, measure) {
            let button = Button {
                area,
                content: Content::Words(words),
                kind: Kind::Action,
                state: State::default(),
                behind: model.palette.selected_block,
                asks,
            };
            // What it asks comes out of `input`.
            let _ = button.draw(model, pointer, measure, into);
        }
    }
}

/// Where and when a command ran, for how long and, if it failed, how.
fn said(
    model: &Model,
    block: &BlockView,
    head: i32,
    measure: &dyn TextMeasure,
    into: &mut DrawList,
) {
    let scale = model.scale;
    let palette = model.palette;
    let row = Rect {
        x: 0,
        y: head,
        width: model.window.0,
        height: Height::Control.px(scale),
    };
    let ran = block.ran.as_ref().and_then(|ran| ran.took.as_deref());
    let took = ran.or(block.facts.running.as_deref());
    let data = [
        (block.facts.folder.as_deref(), palette.accent_text),
        (block.facts.branch.as_deref(), palette.text_secondary),
        (took, palette.text_secondary),
        (block.facts.at.as_deref(), palette.text_secondary),
    ];
    let mut x = signed(Space::Two.px(scale));
    let gap = Space::One.px(scale);
    for (said, color) in data {
        let Some(said) = said else { continue };
        let letters = Ink {
            font: TextStyle::Meta.font(),
            size: TextStyle::Meta.px(scale),
            color,
        };
        let wide = letters.beside(x, row, said.into(), measure, into);
        x = x.saturating_add(signed(wide + gap));
    }
    if let Some(code) = failed(block) {
        let words = fill(model.language, Text::FailedWithCode, &[&code]);
        let down = (row.height.saturating_sub(Height::Chip.px(scale))) / 2;
        let at = (x, head + signed(down));
        chip::draw(model, at, &words, chip::Kind::Fail, measure, into);
    }
}

/// What can be done with the chosen block, against the right: where each button
/// is, what it says and what it asks.
fn actions(
    model: &Model,
    block: &BlockView,
    measure: &dyn TextMeasure,
) -> Vec<(Rect, &'static str, Action)> {
    let Some(head) = block.head.filter(|_| block.selected) else {
        return Vec::new();
    };
    let scale = model.scale;
    let repeat = block
        .facts
        .repeatable
        .then_some((Text::RepeatCommand, Action::RepeatBlock(block.id)));
    let copy = (Text::CopyOutput, Action::CopyBlock(block.id));
    let mut end = signed(model.window.0.saturating_sub(Space::Two.px(scale)));
    // From the right.
    repeat
        .into_iter()
        .chain([copy])
        .map(|(words, asks)| {
            let words = text(model.language, words);
            let style = TextStyle::Meta;
            let wide = measure.width(words, style.font(), style.px(scale));
            let width = wide + Space::One.px(scale) * 2;
            end = end.saturating_sub(signed(width));
            let area = Rect {
                x: end,
                y: head,
                width,
                height: Height::Control.px(scale),
            };
            (area, words, asks)
        })
        .collect()
}

/// What a press on the output asks of the blocks: what the buttons of the chosen
/// one do. The rest of the output is for [`Action::Output`].
pub fn input(model: &Model, pointer: &Pointer, measure: &dyn TextMeasure) -> Option<Action> {
    let at: Point = pointer.position.filter(|_| pointer.pressed)?;
    let mut buttons = model
        .blocks
        .iter()
        .flat_map(|block| actions(model, block, measure));
    buttons
        .find(|(area, ..)| within(at.0, area.x, area.width) && within(at.1, area.y, area.height))
        .map(|(.., asks)| asks)
}

#[cfg(test)]
mod tests;
