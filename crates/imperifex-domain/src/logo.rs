//! The logo: a leaning arrow of a terminal and an underscore, the only diagonal
//! of the interface (D1). Like the icon of a shell, it is worked out at the size
//! asked for, so that it is sharp at every scale.

/// It is drawn in a box of 24 by 24, with these shapes.
const BOX: f32 = 24.0;
const ARROW: [(f32, f32); 6] = [
    (0.0, 0.0),
    (8.5, 0.0),
    (17.5, 12.0),
    (8.5, 24.0),
    (0.0, 24.0),
    (9.0, 12.0),
];
const UNDERSCORE: [(f32, f32); 4] = [(15.5, 19.0), (24.0, 19.0), (22.5, 24.0), (14.0, 24.0)];

/// The largest side worked out: far more than the logo at any scale.
const MOST: u32 = 256;
/// Each pixel is looked at in so many places across and down.
const LOOKS: u32 = 4;

/// How much of each pixel of a square of `side` pixels the logo covers, row by
/// row: `side × side` of them. A side over 256 gives that of 256.
pub fn coverage(side: u32) -> Vec<u8> {
    let side = side.min(MOST);
    (0..side)
        .flat_map(|y| (0..side).map(move |x| (x, y)))
        .map(|(x, y)| of_pixel(x, y, side))
        .collect()
}

fn of_pixel(x: u32, y: u32, side: u32) -> u8 {
    let scale = BOX / side as f32;
    let place = |pixel: u32, look: u32| (pixel as f32 + (look as f32 + 0.5) / LOOKS as f32) * scale;
    let covered = (0..LOOKS)
        .flat_map(|down| (0..LOOKS).map(move |across| (across, down)))
        .filter(|&(across, down)| {
            let point = (place(x, across), place(y, down));
            inside(point, &ARROW) || inside(point, &UNDERSCORE)
        })
        .count();
    // At most all of the looks, so from 0 to 255.
    u8::try_from(covered as u32 * 255 / (LOOKS * LOOKS)).unwrap_or(u8::MAX)
}

/// Whether `point` is inside the shape with these corners: a line from it to the
/// right crosses its sides an odd number of times.
fn inside((x, y): (f32, f32), corners: &[(f32, f32)]) -> bool {
    corners
        .iter()
        .zip(corners.iter().cycle().skip(1))
        .filter(|(from, to)| {
            (from.1 > y) != (to.1 > y)
                && x < from.0 + (y - from.1) / (to.1 - from.1) * (to.0 - from.0)
        })
        .count()
        % 2
        == 1
}

#[cfg(test)]
mod tests;
