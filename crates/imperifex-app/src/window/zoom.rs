//! The size of the grid's letters while the window is open: the settings' one,
//! or the one zoomed to (T8.1).

use imperifex_domain::zoom::ZoomStep;

use super::{redraw_if, Core, WindowCommand};

impl Core {
    /// The size of the grid's letters in points, to measure its cell and to
    /// draw them.
    pub fn font_points(&self) -> f32 {
        self.zoom.points(self.settings.font.size)
    }

    /// How tall a line of the grid is, in times the size of its letters.
    pub fn line_height(&self) -> f32 {
        self.settings.font.line_height
    }

    /// Bigger, smaller, or back to the settings' size. The settings screen
    /// shows that one: it is not zoomed over it.
    pub fn zoom(&mut self, step: ZoomStep) -> Vec<WindowCommand> {
        if self.page.is_open() {
            return Vec::new();
        }
        redraw_if(self.zoom.step(step, self.settings.font.size))
    }

    /// The wheel turned `notches` with `Ctrl`.
    pub(super) fn zoom_by_wheel(&mut self, notches: f32) -> Vec<WindowCommand> {
        redraw_if(self.zoom.wheel(notches, self.settings.font.size))
    }
}
