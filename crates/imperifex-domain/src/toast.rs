//! A short notice: it is seen for a while and goes by itself, and a new one
//! takes the place of the one there is.

use std::time::Duration;

/// How long one is seen.
pub const LASTS: Duration = Duration::from_millis(2600);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Toast {
    pub said: String,
    /// The time of the clock when it was first seen.
    pub shown_at: Duration,
}

impl Toast {
    /// How much longer it is seen; `None` when its time is over.
    pub fn left(&self, now: Duration) -> Option<Duration> {
        let gone = now.saturating_sub(self.shown_at);
        LASTS.checked_sub(gone).filter(|left| !left.is_zero())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_seen_for_two_seconds_and_six_tenths() {
        let toast = Toast {
            said: "done".into(),
            shown_at: Duration::from_secs(10),
        };
        let at = Duration::from_millis;
        assert_eq!(toast.left(at(10_000)), Some(LASTS));
        assert_eq!(toast.left(at(12_000)), Some(at(600)));
        assert_eq!(toast.left(at(12_600)), None);
        assert_eq!(toast.left(at(60_000)), None);
        // A clock that has not got there yet: all of it is left.
        assert_eq!(toast.left(at(9_000)), Some(LASTS));
    }
}
