//! The short notices: what is said now, and how long it has been seen. What
//! asks to be done twice is asked only while its notice is there (P9).

use std::time::Duration;

use imperifex_domain::i18n::{text, Text};
use imperifex_domain::toast::Toast;

use super::{redraw_if, Core, WindowCommand};

#[derive(Default)]
pub(super) struct Notices {
    /// The one seen, and since when.
    seen: Option<Toast>,
    /// The output of a command was just copied.
    copied: bool,
}

impl Core {
    /// What the notice says now.
    pub(super) fn toast(&self) -> Option<String> {
        let pasting = self.paste_warning().or_else(|| self.tab_warning());
        pasting.or_else(|| {
            let copied = self.notices.copied;
            copied.then(|| text(self.language, Text::OutputCopied).into())
        })
    }

    /// Says that something was copied, from the start of its time.
    pub(super) fn say_copied(&mut self) {
        self.notices.copied = true;
        self.notices.seen = None;
    }

    /// Starts the time of a notice that was not there, and takes away the one
    /// whose time is over, with what it asked.
    pub fn age_notice(&mut self, now: Duration) -> Vec<WindowCommand> {
        let Some(said) = self.toast() else {
            self.notices.seen = None;
            return Vec::new();
        };
        match &self.notices.seen {
            Some(seen) if seen.said == said => {
                let over = seen.left(now).is_none();
                if over {
                    self.forget_notices();
                }
                redraw_if(over)
            }
            _ => {
                self.notices.seen = Some(Toast {
                    said,
                    shown_at: now,
                });
                Vec::new()
            }
        }
    }

    /// What was waiting for a time that has come: the window's new size, the
    /// scrolling of a selection and the end of a notice.
    pub fn time_passed(&mut self, now: Duration) -> Vec<WindowCommand> {
        self.facts.now = now;
        let mut commands = self.settle_size(now);
        commands.extend(self.autoscroll());
        commands.extend(self.age_notice(now));
        commands
    }

    /// How long until [`Core::time_passed`] has something to do.
    pub fn wakes_in(&self, now: Duration) -> Option<Duration> {
        let waits = [
            self.settles_in(now),
            self.autoscrolls_in(),
            self.notice_ends_in(now),
        ];
        waits.into_iter().flatten().min()
    }

    /// How long until [`Core::age_notice`] has something to take away.
    pub fn notice_ends_in(&self, now: Duration) -> Option<Duration> {
        self.notices.seen.as_ref()?.left(now)
    }

    fn forget_notices(&mut self) {
        self.pasting.forget();
        self.strip.forget();
        self.notices = Notices::default();
    }
}
