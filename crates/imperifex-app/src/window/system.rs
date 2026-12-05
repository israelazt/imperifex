//! What of the system's looks the window follows: its theme, its high contrast
//! and whether it wants things still.

use imperifex_domain::log_warn;
use imperifex_domain::ports::{SystemAppearance, Wake};
use imperifex_domain::settings::Settings;
use imperifex_domain::theme::{contrast_palette, palette, resolve_theme, Palette, Theme};

use super::{redraw_if, Core, WindowCommand};

/// What the system said last.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Looks {
    pub still: bool,
    /// The frame's colours while the high contrast is on. One is made for each
    /// change of the system's, and kept until the program ends.
    pub contrast: Option<&'static Palette>,
}

impl Looks {
    /// What `appearance` says now; what cannot be known is taken as not asked
    /// for. `before` is kept when its colours are the same.
    pub fn of(appearance: &dyn SystemAppearance, before: Self) -> Self {
        let still = appearance
            .reduced_motion()
            .map_err(|e| log_warn!("whether to animate is not known: {e}"))
            .unwrap_or(false);
        let colors = appearance
            .high_contrast()
            .map_err(|e| log_warn!("the high contrast is not known: {e}"))
            .unwrap_or(None);
        let contrast = colors.map(|colors| {
            let found = contrast_palette(colors);
            match before.contrast {
                Some(kept) if *kept == found => kept,
                _ => &*Box::leak(Box::new(found)),
            }
        });
        Self { still, contrast }
    }

    fn same(self, other: Self) -> bool {
        self.still == other.still && self.contrast == other.contrast
    }
}

pub(super) fn current_theme(settings: &Settings, appearance: &dyn SystemAppearance) -> Theme {
    let dark = appearance
        .dark()
        .map_err(|e| log_warn!("the system theme is not known: {e}"))
        .ok();
    resolve_theme(settings.theme, dark)
}

impl Core {
    /// From now on `changed` is called when the system's looks may have
    /// changed; then [`Core::system_theme_changed`] is to be asked.
    pub fn watch_system(&self, changed: Wake) -> Result<(), String> {
        self.appearance.watch(changed)
    }

    pub fn system_theme_changed(&mut self) -> Vec<WindowCommand> {
        let theme = current_theme(&self.settings, self.appearance.as_ref());
        let looks = Looks::of(self.appearance.as_ref(), self.looks);
        let changed = theme != self.theme || !looks.same(self.looks);
        self.theme = theme;
        self.looks = looks;
        redraw_if(changed)
    }

    /// The colours everything is drawn with.
    pub(super) fn palette(&self) -> &'static Palette {
        self.looks.contrast.unwrap_or_else(|| palette(self.theme))
    }
}
