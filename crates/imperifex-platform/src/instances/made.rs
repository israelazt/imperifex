//! The glyphs of the grid that are made here at the size of the cell, and not
//! asked of a font: see [`box_drawing`].

use imperifex_domain::atlas::GlyphKey;
use imperifex_domain::box_drawing;
use imperifex_domain::font::CellSize;

use super::Picture;

/// Not a face of any font.
const FACE: u32 = u32::MAX - 1;

/// The glyph of `character` in a cell of that size, if it is made here. Its
/// pen is the cell's top left corner.
pub(super) fn key(character: char, cell: CellSize) -> Option<GlyphKey> {
    if !box_drawing::covers(character) {
        return None;
    }
    Some(GlyphKey {
        face: FACE,
        glyph: u16::try_from(u32::from(character)).ok()?,
        // No cell is 65536 pixels wide or tall.
        size: (cell.width.min(0xFFFF) << 16) | cell.height.min(0xFFFF),
    })
}

/// The picture of a glyph of [`key`]; `None` for any other.
pub(super) fn picture(key: GlyphKey) -> Option<Picture> {
    if key.face != FACE {
        return None;
    }
    let (width, height) = (key.size >> 16, key.size & 0xFFFF);
    let character = char::from_u32(u32::from(key.glyph))?;
    Some(Picture {
        left: 0,
        top: 0,
        width,
        height,
        coverage: box_drawing::coverage(character, width, height)?,
    })
}
