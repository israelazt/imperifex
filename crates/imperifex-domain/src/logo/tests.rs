use super::*;

/// How much of the pixel at a place of the box is covered.
fn of(found: &[u8], side: u32, x: f32, y: f32) -> u8 {
    let pixel = |value: f32| (value * side as f32 / BOX) as u32;
    found[(pixel(y) * side + pixel(x)) as usize]
}

#[test]
fn the_arrow_and_the_underscore_are_covered_and_the_rest_is_not() {
    for side in [24, 36, 48] {
        let found = coverage(side);
        assert_eq!(found.len(), (side * side) as usize);
        // Both arms of the arrow, near its tip, and the underscore.
        for (x, y) in [(5.0, 2.0), (13.0, 12.0), (5.0, 22.0), (19.0, 21.5)] {
            assert_eq!(of(&found, side, x, y), 255, "{side}: ({x}, {y})");
        }
        // Behind the arrow, above it on the right and above the underscore.
        for (x, y) in [(2.0, 12.0), (20.0, 3.0), (20.0, 16.0)] {
            assert_eq!(of(&found, side, x, y), 0, "{side}: ({x}, {y})");
        }
    }
}

#[test]
fn the_two_shapes_never_touch() {
    for side in [24u32, 36, 48] {
        let found = coverage(side);
        let row = |y: u32| &found[(y * side) as usize..((y + 1) * side) as usize];
        for y in side * 19 / 24 + 1..side {
            let runs = row(y)
                .split(|&covered| covered == 0)
                .filter(|run| !run.is_empty())
                .count();
            assert_eq!(runs, 2, "{side}: row {y}");
        }
    }
}

#[test]
fn the_arrow_is_the_same_above_and_below() {
    let (side, found) = (48u32, coverage(48));
    let top = |y: u32| &found[(y * side) as usize..(y * side + side / 2) as usize];
    // Its rows over the underscore.
    for y in side - side * 19 / 24..side / 2 {
        assert_eq!(top(y), top(side - 1 - y), "{y}");
    }
}

#[test]
fn its_edges_are_smoothed_and_the_side_is_kept_in_bounds() {
    assert!(coverage(24).iter().any(|&c| c > 0 && c < 255));
    assert!(coverage(0).is_empty());
    assert_eq!(coverage(100_000).len(), (MOST * MOST) as usize);
}
