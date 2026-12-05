//! What is made of the glyphs that fill their cell: stretched with its lines
//! and cut to it.

use imperifex_domain::draw::Rect;
use imperifex_domain::font::CellSize;

use super::super::Instance;

/// The characters that draw lines and blocks. Their glyphs reach past the cell
/// so that they meet those of the next ones, in any font; what reaches past
/// would be painted twice, and brighter, where its edges are smoothed.
pub(super) fn fills_its_cell(character: char) -> bool {
    matches!(character, '\u{2500}'..='\u{259F}')
}

/// `instance` made as much taller, or shorter, as the cell at `area` is than a
/// line of the font, so that what joins one line with the next still does.
pub(super) fn stretched(instance: Instance, area: Rect, cell: CellSize) -> Instance {
    if cell.height == cell.natural || cell.natural == 0 {
        return instance;
    }
    let [x, y, width, height] = instance.area;
    // A place on a screen and a cell are far inside what an `f32` holds.
    let (top, padding) = (area.y as f32, cell.padding() as f32);
    let times = cell.height as f32 / cell.natural as f32;
    let from = (top + (y - top - padding) * times).floor();
    let to = (top + (y + height - top - padding) * times).ceil();
    Instance {
        area: [x, from, width, to - from],
        ..instance
    }
}

/// The part of `instance` that is inside `bounds`, if any is. A glyph keeps the
/// same pixels of its picture where they were, also one drawn taller than it.
pub(super) fn clipped(instance: Instance, bounds: Rect) -> Option<Instance> {
    let [x, y, width, height] = instance.area;
    // A place on a screen is far inside what an `f32` holds exactly.
    let (left, top) = (bounds.x as f32, bounds.y as f32);
    let inside = [
        x.max(left),
        y.max(top),
        (x + width).min(left + bounds.width as f32),
        (y + height).min(top + bounds.height as f32),
    ];
    let [new_x, new_y, right, bottom] = inside;
    if right <= new_x || bottom <= new_y {
        return None;
    }
    let size = [right - new_x, bottom - new_y];
    let mut cut = Instance {
        area: [new_x, new_y, size[0], size[1]],
        ..instance
    };
    if instance.glyph > 0.5 {
        let [from_x, from_y, from_width, from_height] = instance.atlas;
        let (across, down) = (from_width / width, from_height / height);
        cut.atlas = [
            from_x + (new_x - x) * across,
            from_y + (new_y - y) * down,
            size[0] * across,
            size[1] * down,
        ];
    }
    Some(cut)
}

/// Cuts what was added to `into` from `start` on to what is inside `bounds`.
pub(super) fn clip_from(into: &mut Vec<Instance>, start: usize, bounds: Rect) {
    let mut kept = start;
    for at in start..into.len() {
        if let Some(inside) = clipped(into[at], bounds) {
            into[kept] = inside;
            kept += 1;
        }
    }
    into.truncate(kept);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_drawn_for_the_fonts_height_fills_a_taller_cell() {
        let cell = CellSize {
            width: 8,
            height: 24,
            baseline: 18,
            natural: 20,
        };
        let area = Rect {
            x: 0,
            y: 100,
            width: 8,
            height: 24,
        };
        // A glyph as tall as a line of the font, in the middle of the cell.
        let whole = Instance {
            area: [0.0, 102.0, 8.0, 20.0],
            atlas: [40.0, 50.0, 8.0, 20.0],
            glyph: 1.0,
            ..Instance::default()
        };
        let found = stretched(whole, area, cell);
        assert_eq!(found.area, [0.0, 100.0, 8.0, 24.0]);
        assert_eq!(found.atlas, whole.atlas);
        let natural = CellSize {
            natural: 24,
            ..cell
        };
        assert_eq!(stretched(whole, area, natural), whole);
        // Cut to half of it, it keeps half of its picture.
        let half = Rect { height: 12, ..area };
        let cut = clipped(found, half).expect("part of it");
        assert_eq!(cut.area, [0.0, 100.0, 8.0, 12.0]);
        assert_eq!(cut.atlas, [40.0, 50.0, 8.0, 10.0]);
    }
}
