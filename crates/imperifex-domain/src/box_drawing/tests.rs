use super::*;

const W: u32 = 10;
const H: u32 = 24;

fn of(character: char) -> Vec<u8> {
    coverage(character, W, H).expect("made here")
}

fn at(found: &[u8], x: u32, y: u32) -> u8 {
    found[(y * W + x) as usize]
}

fn column(found: &[u8], x: u32) -> Vec<bool> {
    (0..H).map(|y| at(found, x, y) == 255).collect()
}

#[test]
fn a_line_goes_from_one_side_of_the_cell_to_the_other() {
    // One pixel thick in a cell 10 wide, its middle column and row.
    assert!(column(&of('│'), 4).iter().all(|&on| on));
    let level = of('─');
    assert!((0..W).all(|x| at(&level, x, 11) == 255));
    assert_eq!(level.iter().filter(|&&c| c > 0).count(), W as usize);
    // The heavy one is twice as thick.
    assert_eq!(of('━').iter().filter(|&&c| c > 0).count(), 2 * W as usize);
}

#[test]
fn the_arms_of_a_corner_join_and_stop_there() {
    let corner = of('┌');
    assert_eq!(at(&corner, 4, 11), 255);
    assert_eq!((at(&corner, 9, 11), at(&corner, 4, 23)), (255, 255));
    assert_eq!((at(&corner, 0, 11), at(&corner, 4, 0)), (0, 0));
    // A heavy arm across a light one leaves no notch.
    let mixed = of('┎');
    assert_eq!((at(&mixed, 4, 11), at(&mixed, 5, 11)), (255, 255));
}

#[test]
fn a_half_line_stops_in_the_middle() {
    let up = column(&of('╵'), 4);
    assert!(up[0] && !up[23]);
}

#[test]
fn a_turn_meets_the_straight_lines_at_the_sides_of_its_cell() {
    let (turn, level, upright) = (of('╭'), of('─'), of('│'));
    for y in 0..H {
        assert_eq!(at(&turn, W - 1, y), at(&level, W - 1, y), "{y}");
    }
    for x in 0..W {
        assert_eq!(at(&turn, x, H - 1), at(&upright, x, H - 1), "{x}");
    }
    // It does not go through the corner the straight ones would.
    assert!(at(&turn, 4, 11) < 128);
}

#[test]
fn blocks_fill_their_part_of_the_cell() {
    assert!(of('█').iter().all(|&c| c == 255));
    let upper = of('▀');
    assert_eq!((at(&upper, 0, 11), at(&upper, 0, 12)), (255, 0));
    let lower = of('▄');
    assert_eq!((at(&lower, 0, 11), at(&lower, 0, 12)), (0, 255));
    let left = of('▌');
    assert_eq!((at(&left, 4, 0), at(&left, 5, 0)), (255, 0));
    let checker = of('▚');
    assert_eq!(
        (at(&checker, 0, 0), at(&checker, 9, 23), at(&checker, 9, 0)),
        (255, 255, 0)
    );
}

#[test]
fn what_is_left_to_the_font_and_empty_cells() {
    for character in ['a', '═', '╌', '╱', '░'] {
        assert!(
            !covers(character) && coverage(character, W, H).is_none(),
            "{character}"
        );
    }
    for code in 0x2500..=0x259F {
        let character = char::from_u32(code).unwrap();
        assert_eq!(
            covers(character),
            coverage(character, 0, 0).is_some(),
            "{character}"
        );
    }
}
