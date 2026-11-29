//! Making the grid's letters bigger or smaller for as long as the window lasts
//! (T8.1). The size in the settings does not change.

use crate::settings_page::next_size;

/// What is asked of the zoom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoomStep {
    In,
    Out,
    /// Back to the size in the settings.
    Reset,
}

/// What the key of `character` asks with these held. `AltGr`, which Windows
/// gives as `Ctrl` and `Alt`, writes. Both `+` and `=` are taken: on a Latin
/// American keyboard `=` needs `Shift` and `+` has a key of its own.
pub fn zoom_key(character: &str, ctrl: bool, alt: bool) -> Option<ZoomStep> {
    if !ctrl || alt {
        return None;
    }
    match character {
        "+" | "=" => Some(ZoomStep::In),
        "-" => Some(ZoomStep::Out),
        "0" => Some(ZoomStep::Reset),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Zoom {
    /// The size in points in place of the settings' one, while zoomed.
    points: Option<f32>,
    /// What the wheel turned that does not make a whole notch yet.
    rest: f32,
}

impl Zoom {
    /// The size of the grid's letters in points, `set` being the settings' one.
    pub fn points(&self, set: f32) -> f32 {
        self.points.unwrap_or(set)
    }

    /// A point bigger or smaller, within the sizes of the settings, or back to
    /// theirs. `true` if the size changed.
    pub fn step(&mut self, step: ZoomStep, set: f32) -> bool {
        let before = self.points(set);
        self.points = match step {
            ZoomStep::In => Some(next_size(before, true)),
            ZoomStep::Out => Some(next_size(before, false)),
            ZoomStep::Reset => None,
        };
        self.points(set) != before
    }

    /// The wheel turned `notches`, up when positive: a point for each whole
    /// one. A touchpad turns it a little at a time. `true` if the size changed.
    pub fn wheel(&mut self, notches: f32, set: f32) -> bool {
        // Turning the other way drops what was left over.
        if self.rest * notches < 0.0 {
            self.rest = 0.0;
        }
        let total = self.rest + notches;
        self.rest = total.fract();
        let step = if total > 0.0 {
            ZoomStep::In
        } else {
            ZoomStep::Out
        };
        // More notches than there are sizes change nothing more.
        let times = total.trunc().abs().min(100.0) as u32;
        (0..times).fold(false, |changed, _| self.step(step, set) || changed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keys_of_both_keyboards_zoom_and_altgr_writes() {
        for (character, step) in [
            ("+", ZoomStep::In),
            ("=", ZoomStep::In),
            ("-", ZoomStep::Out),
            ("0", ZoomStep::Reset),
        ] {
            assert_eq!(zoom_key(character, true, false), Some(step), "{character}");
            assert_eq!(zoom_key(character, false, false), None, "{character}");
            assert_eq!(zoom_key(character, true, true), None, "{character}");
        }
        // `Ctrl`+`_` is the program's: some undo with it.
        assert_eq!(zoom_key("_", true, false), None);
        assert_eq!(zoom_key("1", true, false), None);
    }

    #[test]
    fn it_goes_a_point_at_a_time_and_back_to_the_settings_size() {
        let mut zoom = Zoom::default();
        assert_eq!(zoom.points(12.0), 12.0);
        assert!(zoom.step(ZoomStep::In, 12.0));
        assert!(zoom.step(ZoomStep::In, 12.0));
        assert_eq!(zoom.points(12.0), 14.0);
        assert!(zoom.step(ZoomStep::Out, 12.0));
        assert_eq!(zoom.points(12.0), 13.0);
        assert!(zoom.step(ZoomStep::Reset, 12.0));
        assert_eq!(zoom.points(12.0), 12.0);
        assert!(!zoom.step(ZoomStep::Reset, 12.0));
    }

    #[test]
    fn it_stops_at_the_smallest_and_the_largest_size() {
        let mut zoom = Zoom::default();
        assert!(!zoom.step(ZoomStep::In, 72.0));
        assert_eq!(zoom.points(72.0), 72.0);
        let mut zoom = Zoom::default();
        assert!(!zoom.step(ZoomStep::Out, 6.0));
        assert_eq!(zoom.points(6.0), 6.0);
        assert!(zoom.wheel(1000.0, 12.0));
        assert_eq!(zoom.points(12.0), 72.0);
    }

    #[test]
    fn what_the_wheel_turns_adds_up_to_whole_notches() {
        let mut zoom = Zoom::default();
        assert!(!zoom.wheel(0.4, 12.0));
        assert!(!zoom.wheel(0.4, 12.0));
        assert!(zoom.wheel(0.4, 12.0));
        assert_eq!(zoom.points(12.0), 13.0);
        // Turning the other way starts from nothing.
        assert!(!zoom.wheel(-0.9, 12.0));
        assert!(zoom.wheel(-2.2, 12.0));
        assert_eq!(zoom.points(12.0), 10.0);
    }
}
