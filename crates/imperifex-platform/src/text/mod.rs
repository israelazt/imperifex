//! The letters, with DirectWrite (T-D14): it measures them for the interface and
//! pictures them for the renderer. The interface's words, its icons and the
//! grid's font by default are the program's own ([`embedded`]); the rest are
//! those of Windows.

mod embedded;
mod face;
mod fallback;
mod raster;

use std::cell::RefCell;
use std::collections::HashMap;

use imperifex_domain::atlas::GlyphKey;
use imperifex_domain::draw::{Icon, UiFont, Weight};
use imperifex_domain::font::{cell_size, CellSize};
use imperifex_domain::log_warn;
use imperifex_domain::ports::TextMeasure;
use imperifex_domain::{logo, prompt_icon};
use windows::Win32::Graphics::DirectWrite::{
    DWriteCreateFactory, IDWriteFactory2, IDWriteFontCollection, IDWriteFontFamily,
    DWRITE_FACTORY_TYPE_SHARED,
};

use crate::instances::{GlyphSource, GridLook, Picture, Shaped};
use face::{Face, Look};

/// What the words and the icons use if the program's fonts cannot be loaded.
const SPARE_WORDS: [&str; 2] = ["Arial Narrow", "Segoe UI"];
/// What the grid uses when the chosen font is neither carried nor installed.
const SPARE: &str = "Consolas";

/// Where each face is in the list: its number in a [`GlyphKey`]. The first four
/// are those of the words, in the order of [`Weight::ALL`].
const ICONS_FACE: u32 = 4;
/// Not a face of Windows: what is drawn by the program itself.
const DRAWN_FACE: u32 = u32::MAX;
/// The first of the grid's four, in the order of [`Look::ALL`].
const GRID_FACES: u32 = 5;

/// For a character and the face that does not have it: the face that stands
/// in, and by how much to scale its letters; `None` when no font has it.
type StandIns = HashMap<(char, u32), Option<(u32, f32)>>;

pub struct DirectWriteText {
    factory: IDWriteFactory2,
    collection: IDWriteFontCollection,
    /// The first ones are fixed; those of fallback are added as needed.
    faces: RefCell<Vec<Face>>,
    stand_ins: RefCell<StandIns>,
    /// For each face of the words, how far the pen moves after its widest
    /// figure, in design units.
    figures: [f32; 4],
    found: bool,
    /// The program's own fonts, if they could be loaded. Last, so that the
    /// faces go before what reads their files.
    own: Option<embedded::Embedded>,
}

impl DirectWriteText {
    /// With `grid_family` for the grid, or Consolas if it is not installed:
    /// [`DirectWriteText::found_grid_font`] says which.
    pub fn new(grid_family: &str) -> Result<Self, String> {
        // SAFETY: it only takes the kind of factory.
        let factory: IDWriteFactory2 = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) }
            .map_err(failed("DWriteCreateFactory"))?;
        let collection = face::system_fonts(&factory)?;
        let own = embedded::Embedded::load(&factory)
            .map_err(|error| log_warn!("the program's fonts: {error}"))
            .ok();
        let carried = own.as_ref().map(|own| &own.collection);
        let wanted = either(carried, &collection, grid_family)?;
        let found = wanted.is_some();
        let grid = match wanted {
            Some(family) => family,
            None => face::installed(&collection, &[SPARE])?,
        };
        let words = match either(carried, &collection, embedded::WORDS)? {
            Some(family) => family,
            None => face::installed(&collection, &SPARE_WORDS)?,
        };
        let icons = match either(carried, &collection, embedded::ICONS)? {
            Some(family) => family,
            None => words.clone(),
        };
        let mut faces = Vec::new();
        let mut figures = [0.0; 4];
        for (weight, widest) in Weight::ALL.into_iter().zip(&mut figures) {
            let face = Face::weighted(&words, weight)?;
            *widest = face.widest_figure()?;
            faces.push(face);
        }
        faces.push(Face::of(&icons, Look::REGULAR)?);
        for look in Look::ALL {
            faces.push(Face::of(&grid, look)?);
        }
        Ok(Self {
            factory,
            collection,
            faces: RefCell::new(faces),
            stand_ins: RefCell::default(),
            figures,
            found,
            own,
        })
    }

    pub fn found_grid_font(&self) -> bool {
        self.found
    }

    /// Whether a family is carried or installed; one that cannot be asked about
    /// is not.
    pub fn has_family(&self, name: &str) -> bool {
        let carried = self.own.as_ref().map(|own| &own.collection);
        either(carried, &self.collection, name)
            .map_err(|error| log_warn!("{name}: {error}"))
            .is_ok_and(|found| found.is_some())
    }

    /// The cell of the grid for letters of `points` at the window's `scale`,
    /// with lines `line_height` times as tall as those.
    pub fn cell(&self, points: f32, scale: f32, line_height: f32) -> Result<CellSize, String> {
        let faces = self.faces.borrow();
        let metrics = face_at(&faces, GRID_FACES)?.metrics;
        Ok(cell_size(&metrics, points, scale, Some(line_height)))
    }

    /// The glyph of `character` in the face `wanted`, or in one that stands in
    /// for it when that one does not have it.
    fn shape_in(&self, wanted: u32, character: char, size: f32) -> Result<Shaped, String> {
        let has = face_at(&self.faces.borrow(), wanted)?.glyph(character)?;
        let (number, size) = match has {
            0 if wanted != ICONS_FACE => match self.stand_in(wanted, character) {
                Some((other, scale)) => (other, size * scale),
                None => (wanted, size),
            },
            _ => (wanted, size),
        };
        let faces = self.faces.borrow();
        let face = face_at(&faces, number)?;
        let glyph = face.glyph(character)?;
        Ok(Shaped {
            key: GlyphKey {
                face: number,
                glyph,
                // In 64ths of a pixel; never negative, so the cast cannot wrap.
                size: (size * 64.0).round().max(0.0) as u32,
            },
            advance: face.advance(glyph, size)?,
        })
    }

    /// Asked of Windows once for each character and face.
    fn stand_in(&self, wanted: u32, character: char) -> Option<(u32, f32)> {
        if let Some(known) = self.stand_ins.borrow().get(&(character, wanted)) {
            return *known;
        }
        let found = self
            .ask_for_stand_in(wanted, character)
            .map_err(|error| log_warn!("no other font for {character:?}: {error}"))
            .ok()
            .flatten();
        self.stand_ins
            .borrow_mut()
            .insert((character, wanted), found);
        found
    }

    fn ask_for_stand_in(&self, wanted: u32, character: char) -> Result<Option<(u32, f32)>, String> {
        let look = Look::of_number(wanted);
        let Some((face, scale)) =
            fallback::face_for(&self.factory, &self.collection, character, look)?
        else {
            return Ok(None);
        };
        let mut faces = self.faces.borrow_mut();
        // The same font standing in for another character is the same face.
        let number = match faces.iter().position(|other| other.is_same(&face)) {
            Some(number) => number,
            None => {
                faces.push(face);
                faces.len() - 1
            }
        };
        let number = u32::try_from(number).map_err(|_| "too many fonts".to_string())?;
        Ok(Some((number, scale)))
    }

    /// What there is to know of the face of one of the interface's fonts.
    fn of_ui(&self, font: UiFont) -> Option<imperifex_domain::font::FontMetrics> {
        let faces = self.faces.borrow();
        face_at(&faces, number_of(font)).ok().map(|f| f.metrics)
    }
}

fn number_of(font: UiFont) -> u32 {
    match font {
        // In the order of [`Weight::ALL`].
        UiFont::Ui(Weight::Medium) => 0,
        UiFont::Ui(Weight::SemiBold) => 1,
        UiFont::Ui(Weight::Bold) => 2,
        UiFont::Ui(Weight::ExtraBold) => 3,
        UiFont::Icons => ICONS_FACE,
        UiFont::Mono { bold } => GRID_FACES + u32::from(bold),
    }
}

/// The family `name` among those carried, or else among those installed.
fn either(
    carried: Option<&IDWriteFontCollection>,
    installed: &IDWriteFontCollection,
    name: &str,
) -> Result<Option<IDWriteFontFamily>, String> {
    if let Some(carried) = carried {
        if let Some(found) = face::family(carried, name)? {
            return Ok(Some(found));
        }
    }
    face::family(installed, name)
}

fn face_at(faces: &[Face], number: u32) -> Result<&Face, String> {
    usize::try_from(number)
        .ok()
        .and_then(|at| faces.get(at))
        .ok_or_else(|| format!("there is no face {number}"))
}

/// The drawn icon that `character` names, if it is one of the interface's.
fn drawn(font: UiFont, character: char) -> Option<Icon> {
    (font == UiFont::Icons)
        .then(|| {
            Icon::ALL
                .into_iter()
                .find(|icon| icon.is_drawn() && icon.character() == character)
        })
        .flatten()
}

/// A drawn icon: as wide as its size, like those of the icon font.
fn shape_drawn(icon: Icon, size: u32) -> Shaped {
    Shaped {
        key: GlyphKey {
            face: DRAWN_FACE,
            glyph: u16::from(icon == Icon::Logo),
            size: size.saturating_mul(64),
        },
        advance: size as f32,
    }
}

impl GlyphSource for DirectWriteText {
    fn shape(&self, font: UiFont, character: char, size: u32) -> Option<Shaped> {
        if let Some(icon) = drawn(font, character) {
            return Some(shape_drawn(icon, size));
        }
        let number = number_of(font);
        let mut shaped = self
            .shape_in(number, character, size as f32)
            .map_err(|error| log_warn!("{character:?} cannot be drawn: {error}"))
            .ok()?;
        if matches!(font, UiFont::Ui(_)) && character.is_ascii_digit() {
            let widest = usize::try_from(number)
                .ok()
                .and_then(|at| self.figures.get(at))?;
            shaped.advance = self.of_ui(font)?.pixels(*widest, size as f32);
        }
        Some(shaped)
    }

    fn shape_grid(&self, character: char, look: GridLook, size: f32) -> Option<Shaped> {
        // In the order of [`Look::ALL`].
        let face = GRID_FACES + u32::from(look.bold) + 2 * u32::from(look.italic);
        self.shape_in(face, character, size)
            .map_err(|error| log_warn!("{character:?} cannot be drawn: {error}"))
            .ok()
    }

    fn picture(&self, key: GlyphKey) -> Result<Picture, String> {
        if key.face == DRAWN_FACE {
            let side = key.size / 64;
            let coverage = match key.glyph {
                0 => prompt_icon::coverage(side),
                _ => logo::coverage(side),
            };
            return Ok(Picture {
                left: 0,
                // Its top where that of the icon font's line is.
                top: -self.ascent(UiFont::Icons, side),
                width: side,
                height: side,
                coverage,
            });
        }
        let faces = self.faces.borrow();
        let face = face_at(&faces, key.face)?;
        raster::picture(&self.factory, face, key.glyph, key.size as f32 / 64.0)
    }

    fn ascent(&self, font: UiFont, size: u32) -> i32 {
        self.of_ui(font).map_or(0, |metrics| {
            let ascent = metrics.pixels(f32::from(metrics.ascent), size as f32);
            ascent.round() as i32
        })
    }
}

impl TextMeasure for DirectWriteText {
    fn width(&self, text: &str, font: UiFont, size: u32) -> u32 {
        let advances: f32 = text
            .chars()
            .filter_map(|character| self.shape(font, character, size))
            .map(|shaped| shaped.advance)
            .sum();
        // A sum of advances: never negative.
        advances.ceil() as u32
    }

    fn line_height(&self, font: UiFont, size: u32) -> u32 {
        self.of_ui(font).map_or(0, |metrics| {
            // An icon is its square: the gap the file asks between lines would
            // move it off the middle.
            let units = match font {
                UiFont::Icons => f32::from(metrics.ascent) + f32::from(metrics.descent),
                _ => metrics.line_units(),
            };
            let line = metrics.pixels(units, size as f32);
            line.ceil().max(0.0) as u32
        })
    }
}

/// Says which call an error came from.
fn failed(call: &'static str) -> impl Fn(windows::core::Error) -> String {
    move |error| format!("{call}: {error}")
}

/// What a call that went well was to give.
fn created<T>(object: Option<T>) -> Result<T, String> {
    object.ok_or_else(|| "DirectWrite gave no object".into())
}

#[cfg(test)]
mod tests;
