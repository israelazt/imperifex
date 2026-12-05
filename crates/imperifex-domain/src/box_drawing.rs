//! The lines and blocks that join one cell with the next, made at the size of
//! the cell: those of a font are made for its own line, and leave gaps in
//! another. Dashed and double lines, diagonals and shades are left to the font.

/// The arms of each line, from its middle up, right, down and left: none (0),
/// light (1) or heavy (2).
#[rustfmt::skip]
const LINES: [(char, [u8; 4]); 80] = [
    ('\u{2500}', [0, 1, 0, 1]),
    ('\u{2501}', [0, 2, 0, 2]),
    ('\u{2502}', [1, 0, 1, 0]),
    ('\u{2503}', [2, 0, 2, 0]),
    ('\u{250C}', [0, 1, 1, 0]),
    ('\u{250D}', [0, 2, 1, 0]),
    ('\u{250E}', [0, 1, 2, 0]),
    ('\u{250F}', [0, 2, 2, 0]),
    ('\u{2510}', [0, 0, 1, 1]),
    ('\u{2511}', [0, 0, 1, 2]),
    ('\u{2512}', [0, 0, 2, 1]),
    ('\u{2513}', [0, 0, 2, 2]),
    ('\u{2514}', [1, 1, 0, 0]),
    ('\u{2515}', [1, 2, 0, 0]),
    ('\u{2516}', [2, 1, 0, 0]),
    ('\u{2517}', [2, 2, 0, 0]),
    ('\u{2518}', [1, 0, 0, 1]),
    ('\u{2519}', [1, 0, 0, 2]),
    ('\u{251A}', [2, 0, 0, 1]),
    ('\u{251B}', [2, 0, 0, 2]),
    ('\u{251C}', [1, 1, 1, 0]),
    ('\u{251D}', [1, 2, 1, 0]),
    ('\u{251E}', [2, 1, 1, 0]),
    ('\u{251F}', [1, 1, 2, 0]),
    ('\u{2520}', [2, 1, 2, 0]),
    ('\u{2521}', [2, 2, 1, 0]),
    ('\u{2522}', [1, 2, 2, 0]),
    ('\u{2523}', [2, 2, 2, 0]),
    ('\u{2524}', [1, 0, 1, 1]),
    ('\u{2525}', [1, 0, 1, 2]),
    ('\u{2526}', [2, 0, 1, 1]),
    ('\u{2527}', [1, 0, 2, 1]),
    ('\u{2528}', [2, 0, 2, 1]),
    ('\u{2529}', [2, 0, 1, 2]),
    ('\u{252A}', [1, 0, 2, 2]),
    ('\u{252B}', [2, 0, 2, 2]),
    ('\u{252C}', [0, 1, 1, 1]),
    ('\u{252D}', [0, 1, 1, 2]),
    ('\u{252E}', [0, 2, 1, 1]),
    ('\u{252F}', [0, 2, 1, 2]),
    ('\u{2530}', [0, 1, 2, 1]),
    ('\u{2531}', [0, 1, 2, 2]),
    ('\u{2532}', [0, 2, 2, 1]),
    ('\u{2533}', [0, 2, 2, 2]),
    ('\u{2534}', [1, 1, 0, 1]),
    ('\u{2535}', [1, 1, 0, 2]),
    ('\u{2536}', [1, 2, 0, 1]),
    ('\u{2537}', [1, 2, 0, 2]),
    ('\u{2538}', [2, 1, 0, 1]),
    ('\u{2539}', [2, 1, 0, 2]),
    ('\u{253A}', [2, 2, 0, 1]),
    ('\u{253B}', [2, 2, 0, 2]),
    ('\u{253C}', [1, 1, 1, 1]),
    ('\u{253D}', [1, 1, 1, 2]),
    ('\u{253E}', [1, 2, 1, 1]),
    ('\u{253F}', [1, 2, 1, 2]),
    ('\u{2540}', [2, 1, 1, 1]),
    ('\u{2541}', [1, 1, 2, 1]),
    ('\u{2542}', [2, 1, 2, 1]),
    ('\u{2543}', [2, 1, 1, 2]),
    ('\u{2544}', [2, 2, 1, 1]),
    ('\u{2545}', [1, 1, 2, 2]),
    ('\u{2546}', [1, 2, 2, 1]),
    ('\u{2547}', [2, 2, 1, 2]),
    ('\u{2548}', [1, 2, 2, 2]),
    ('\u{2549}', [2, 1, 2, 2]),
    ('\u{254A}', [2, 2, 2, 1]),
    ('\u{254B}', [2, 2, 2, 2]),
    ('\u{2574}', [0, 0, 0, 1]),
    ('\u{2575}', [1, 0, 0, 0]),
    ('\u{2576}', [0, 1, 0, 0]),
    ('\u{2577}', [0, 0, 1, 0]),
    ('\u{2578}', [0, 0, 0, 2]),
    ('\u{2579}', [2, 0, 0, 0]),
    ('\u{257A}', [0, 2, 0, 0]),
    ('\u{257B}', [0, 0, 2, 0]),
    ('\u{257C}', [0, 2, 0, 1]),
    ('\u{257D}', [1, 0, 2, 0]),
    ('\u{257E}', [0, 1, 0, 2]),
    ('\u{257F}', [2, 0, 1, 0]),
];

/// The corners with a turn: whether their arms go down (and not up) and right
/// (and not left).
const TURNS: [(char, bool, bool); 4] = [
    ('\u{256D}', true, true),
    ('\u{256E}', true, false),
    ('\u{256F}', false, false),
    ('\u{2570}', false, true),
];

/// A part of the cell, in eighths of it: from the left, from the top, to the
/// right and to the bottom.
type Part = [u32; 4];

const QUADRANTS: [Part; 4] = [[0, 0, 4, 4], [4, 0, 8, 4], [0, 4, 4, 8], [4, 4, 8, 8]];

/// The largest side worked out: far more than a cell at any size.
const MOST: u32 = 1024;
/// Each pixel of a turn is looked at in so many places across and down.
const LOOKS: u32 = 4;

/// How much of each pixel of a cell of `width` by `height` pixels `character`
/// covers, row by row; `None` when it is not one of those made here.
pub fn coverage(character: char, width: u32, height: u32) -> Option<Vec<u8>> {
    let (width, height) = (width.min(MOST), height.min(MOST));
    if let Some(parts) = blocks(character) {
        return Some(filled(
            width,
            height,
            parts.iter().map(|&part| of_eighths(part, width, height)),
        ));
    }
    let light = ((width + 4) / 8).max(1);
    let thick = |weight: u8| light * u32::from(weight);
    if let Some(&(_, arms)) = LINES.iter().find(|(found, _)| *found == character) {
        return Some(filled(
            width,
            height,
            lines(arms.map(thick), (width, height)),
        ));
    }
    let &(_, down, right) = TURNS.iter().find(|(found, ..)| *found == character)?;
    Some(turn((down, right), light, (width, height)))
}

/// Whether `character` is one of those made here.
pub fn covers(character: char) -> bool {
    blocks(character).is_some()
        || LINES.iter().any(|(found, _)| *found == character)
        || TURNS.iter().any(|(found, ..)| *found == character)
}

/// The parts a block fills.
fn blocks(character: char) -> Option<Vec<Part>> {
    let code = u32::from(character);
    let quadrants: &[Part] = match character {
        '\u{2580}' => return Some(vec![[0, 0, 8, 4]]),
        // From one eighth at the bottom to the whole cell.
        '\u{2581}'..='\u{2588}' => return Some(vec![[0, 8 - (code - 0x2580), 8, 8]]),
        // From seven eighths at the left to one.
        '\u{2589}'..='\u{258F}' => return Some(vec![[0, 0, 0x2590 - code, 8]]),
        '\u{2590}' => return Some(vec![[4, 0, 8, 8]]),
        '\u{2594}' => return Some(vec![[0, 0, 8, 1]]),
        '\u{2595}' => return Some(vec![[7, 0, 8, 8]]),
        '\u{2596}' => &[QUADRANTS[2]],
        '\u{2597}' => &[QUADRANTS[3]],
        '\u{2598}' => &[QUADRANTS[0]],
        '\u{2599}' => &[QUADRANTS[0], QUADRANTS[2], QUADRANTS[3]],
        '\u{259A}' => &[QUADRANTS[0], QUADRANTS[3]],
        '\u{259B}' => &[QUADRANTS[0], QUADRANTS[1], QUADRANTS[2]],
        '\u{259C}' => &[QUADRANTS[0], QUADRANTS[1], QUADRANTS[3]],
        '\u{259D}' => &[QUADRANTS[1]],
        '\u{259E}' => &[QUADRANTS[1], QUADRANTS[2]],
        '\u{259F}' => &[QUADRANTS[1], QUADRANTS[2], QUADRANTS[3]],
        _ => return None,
    };
    Some(quadrants.to_vec())
}

/// A rectangle of pixels: from the left, from the top, to the right and to the
/// bottom.
type Area = [u32; 4];

fn of_eighths([left, top, right, bottom]: Part, width: u32, height: u32) -> Area {
    let at = |eighths: u32, side: u32| (eighths * side + 4) / 8;
    [
        at(left, width),
        at(top, height),
        at(right, width),
        at(bottom, height),
    ]
}

/// The rectangles of the arms, each `thick` pixels (0 for none). Each goes past
/// the middle as far as the thickest of those across it, so that they join.
fn lines(
    [up, right, down, left]: [u32; 4],
    (width, height): (u32, u32),
) -> impl Iterator<Item = Area> {
    let before = |side: u32, thick: u32| side.saturating_sub(thick) / 2;
    let across = left.max(right);
    let along = up.max(down);
    // An arm with none across it stops in the middle.
    let reach = |side: u32, other: u32| (before(side, other), before(side, other) + other);
    let (top, bottom) = reach(height, across);
    let (near, far) = reach(width, along);
    let upright = |thick: u32, from: u32, to: u32| {
        let x = before(width, thick);
        (thick > 0).then_some([x, from, x + thick, to])
    };
    let level = |thick: u32, from: u32, to: u32| {
        let y = before(height, thick);
        (thick > 0).then_some([from, y, to, y + thick])
    };
    [
        upright(up, 0, bottom),
        upright(down, top, height),
        level(left, 0, far),
        level(right, near, width),
    ]
    .into_iter()
    .flatten()
}

fn filled(width: u32, height: u32, areas: impl Iterator<Item = Area>) -> Vec<u8> {
    let mut found = vec![0u8; (width * height) as usize];
    for [left, top, right, bottom] in areas {
        for y in top..bottom.min(height) {
            for x in left..right.min(width) {
                found[(y * width + x) as usize] = u8::MAX;
            }
        }
    }
    found
}

/// A quarter of a ring that joins the two straight arms of a corner.
fn turn((down, right): (bool, bool), thick: u32, (width, height): (u32, u32)) -> Vec<u8> {
    // Where the straight lines have their middle, so that they meet.
    let middle = |side: u32| (side.saturating_sub(thick) / 2) as f32 + thick as f32 / 2.0;
    let (x, y) = (middle(width), middle(height));
    let radius = (width.min(height) as f32 / 2.0).max(thick as f32);
    let sign = |positive: bool| if positive { 1.0 } else { -1.0 };
    let (across, along) = (sign(right), sign(down));
    let centre = (x + across * radius, y + along * radius);
    let half = thick as f32 / 2.0;
    let on = |(px, py): (f32, f32)| {
        // How far past the centre of the ring, toward the arms' ends.
        let past_x = (px - centre.0) * across;
        let past_y = (py - centre.1) * along;
        if past_x > 0.0 {
            (py - y).abs() <= half
        } else if past_y > 0.0 {
            (px - x).abs() <= half
        } else {
            ((px - centre.0).hypot(py - centre.1) - radius).abs() <= half
        }
    };
    (0..height)
        .flat_map(|row| (0..width).map(move |column| (column, row)))
        .map(|(column, row)| {
            let place = |pixel: u32, look: u32| pixel as f32 + (look as f32 + 0.5) / LOOKS as f32;
            let covered = (0..LOOKS * LOOKS)
                .filter(|look| on((place(column, look % LOOKS), place(row, look / LOOKS))))
                .count();
            u8::try_from(covered as u32 * 255 / (LOOKS * LOOKS)).unwrap_or(u8::MAX)
        })
        .collect()
}

#[cfg(test)]
mod tests;
