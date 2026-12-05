//! Sizes that come out of a font: of the grid's cell, from what the font says.

/// Typographic points in an inch, and logical pixels in one.
const POINTS_PER_INCH: f32 = 72.0;
const PIXELS_PER_INCH: f32 = 96.0;

/// What a font says about itself, in its own design units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontMetrics {
    pub units_per_em: u16,
    /// From the baseline up, and down.
    pub ascent: u16,
    pub descent: u16,
    /// Added between one line and the next.
    pub line_gap: i16,
    /// How far the pen moves after a `0`.
    pub zero_advance: u32,
}

impl FontMetrics {
    /// Design units in physical pixels for letters of `em` pixels. A font that
    /// says it has no units gives 0.
    pub fn pixels(&self, units: f32, em: f32) -> f32 {
        if self.units_per_em == 0 {
            return 0.0;
        }
        units * em / f32::from(self.units_per_em)
    }

    /// From the top of a line to the next one, in design units.
    pub fn line_units(&self) -> f32 {
        f32::from(self.ascent) + f32::from(self.descent) + f32::from(self.line_gap.max(0))
    }
}

/// A cell of the grid in whole physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CellSize {
    pub width: u32,
    pub height: u32,
    /// From the top of the cell down to the line the letters stand on.
    pub baseline: u32,
    /// The height the font asks for a line: what is drawn to join one line
    /// with the next is made from that to [`CellSize::height`].
    pub natural: u32,
}

impl CellSize {
    /// How many columns and rows fit in an area of that many pixels: at least
    /// one of each, and no more than a console takes. What is left over stays
    /// empty at the right and at the bottom.
    /// How far below the cell's top a line as tall as the font asks starts,
    /// with the letters in the middle: negative when the cell is shorter.
    pub fn padding(self) -> i32 {
        // Cells are far smaller than what an `i32` holds.
        (self.height as i32 - self.natural as i32).div_euclid(2)
    }

    pub fn fit(self, width: u32, height: u32) -> (u16, u16) {
        let count = |room: u32, side: u32| {
            let whole = room / side.max(1);
            u16::try_from(whole).unwrap_or(u16::MAX).clamp(1, 1000)
        };
        (count(width, self.width), count(height, self.height))
    }
}

/// The size in physical pixels of letters of `points` at the window's `scale`.
pub fn pixels_of_points(points: f32, scale: f32) -> f32 {
    points * scale * PIXELS_PER_INCH / POINTS_PER_INCH
}

/// The cell for a font at `points` and the window's `scale`, rounded to whole
/// pixels so that every cell falls on the same ones. Never smaller than 1×1.
/// With a `line_height`, the cell is so many times the size of the letters,
/// which stay in its middle; without one, as tall as the font asks.
pub fn cell_size(
    metrics: &FontMetrics,
    points: f32,
    scale: f32,
    line_height: Option<f32>,
) -> CellSize {
    let em = pixels_of_points(points, scale);
    let rounded = |pixels: f32| pixels.round().max(0.0) as u32;
    let whole = |units: f32| rounded(metrics.pixels(units, em));
    let natural = whole(metrics.line_units()).max(1);
    let height = line_height.map_or(natural, |times| rounded(em * times).max(1));
    let mut cell = CellSize {
        width: whole(metrics.zero_advance as f32).max(1),
        height,
        baseline: 0,
        natural,
    };
    let baseline = i64::from(whole(f32::from(metrics.ascent))) + i64::from(cell.padding());
    cell.baseline = u32::try_from(baseline.max(0))
        .unwrap_or(u32::MAX)
        .min(height);
    cell
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Round numbers, close to those of a monospaced font.
    const FONT: FontMetrics = FontMetrics {
        units_per_em: 2000,
        ascent: 1800,
        descent: 500,
        line_gap: 0,
        zero_advance: 1200,
    };

    fn cell(width: u32, height: u32, baseline: u32) -> CellSize {
        CellSize {
            width,
            height,
            baseline,
            natural: height,
        }
    }

    #[test]
    fn twelve_points_are_sixteen_pixels_and_grow_with_the_scale() {
        assert!((pixels_of_points(12.0, 1.0) - 16.0).abs() < 0.001);
        assert_eq!(cell_size(&FONT, 12.0, 1.0, None), cell(10, 18, 14));
        assert_eq!(cell_size(&FONT, 12.0, 1.25, None), cell(12, 23, 18));
        assert_eq!(cell_size(&FONT, 12.0, 1.5, None), cell(14, 28, 22));
    }

    #[test]
    fn the_line_gap_makes_the_cell_taller_unless_it_is_negative() {
        let with = |line_gap| {
            let font = FontMetrics { line_gap, ..FONT };
            cell_size(&font, 12.0, 1.0, None).height
        };
        assert_eq!(with(250), 20);
        assert_eq!(with(-250), 18);
    }

    #[test]
    fn a_line_height_makes_the_cell_and_leaves_the_letters_in_its_middle() {
        // Letters of 16 pixels, whose line the font makes 18 tall.
        let at = |times| cell_size(&FONT, 12.0, 1.0, Some(times));
        let airy = at(1.5);
        assert_eq!((airy.width, airy.height, airy.natural), (10, 24, 18));
        assert_eq!((airy.padding(), airy.baseline), (3, 17));
        let tight = at(1.0);
        assert_eq!(
            (tight.height, tight.padding(), tight.baseline),
            (16, -1, 13)
        );
        let wide = at(2.0);
        assert_eq!((wide.height, wide.baseline), (32, 21));
    }

    #[test]
    fn only_whole_cells_fit_with_at_least_one_and_at_most_a_thousand() {
        let cell = cell(9, 19, 15);
        assert_eq!(cell.fit(900, 380), (100, 20));
        assert_eq!(cell.fit(908, 398), (100, 20));
        assert_eq!(cell.fit(0, 5), (1, 1));
        assert_eq!(cell.fit(100_000, 100_000), (1000, 1000));
        assert_eq!(CellSize::default().fit(5, 5), (5, 5));
    }

    #[test]
    fn a_nonsense_font_or_scale_still_gives_a_cell_of_one_pixel() {
        let empty = FontMetrics {
            units_per_em: 0,
            ..FONT
        };
        assert_eq!(cell_size(&empty, 12.0, 1.0, None), cell(1, 1, 0));
        assert_eq!(cell_size(&FONT, 12.0, -1.0, None), cell(1, 1, 0));
    }
}
