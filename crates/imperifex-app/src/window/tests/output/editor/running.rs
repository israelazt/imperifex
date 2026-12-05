//! What changes while time passes: only the time of a command in view.

use std::time::Duration;

use imperifex_domain::interpret::apply;
use imperifex_domain::ports::{LocalTime, Repository};
use imperifex_domain::sequence::Sequence;

use super::*;
use crate::testing::FakeHistory;

#[test]
fn a_still_window_with_nothing_running_asks_for_no_draw_as_time_passes() {
    let mut core = ran_ls(&FakeHistory::default());
    let later = Duration::from_secs(90);
    assert_eq!(core.wakes_in(later), None);
    assert!(core.time_passed(later).is_empty());
}

#[test]
fn a_running_command_in_view_asks_for_a_draw_once_a_second() {
    let mut core = ran_ls(&FakeHistory::default());
    core.describe_blocks(Box::new(Noon), Box::new(NoRepository), None);
    let tab = core.output.tab_mut().expect("a shell");
    let terminal = tab.terminal_mut();
    for marks in [&["B"][..], &["C"]] {
        if marks == ["C"] {
            terminal.screen_mut().carriage_return();
            terminal.screen_mut().line_feed();
        }
        let mut parts: Vec<&[u8]> = vec![b"133"];
        parts.extend(marks.iter().map(|part| part.as_bytes()));
        apply(terminal, Sequence::Osc(&parts));
    }
    core.facts
        .stamp(core.output.tab_mut().expect("a shell").block_parts());
    let at = |millis| Duration::from_millis(millis);
    assert_eq!(core.time_passed(at(2_300)), [WindowCommand::Redraw]);
    assert_eq!(core.wakes_in(at(2_300)), Some(at(700)));
    assert!(core.time_passed(at(2_900)).is_empty(), "the same second");
    assert_eq!(core.time_passed(at(3_000)), [WindowCommand::Redraw]);
    let blocks = core.model().blocks;
    let running = blocks.iter().find_map(|block| block.facts.running.clone());
    assert_eq!(running.as_deref(), Some("3.0 s"));
}

struct Noon;

impl LocalTime for Noon {
    fn now(&self) -> (u8, u8) {
        (12, 0)
    }
}

struct NoRepository;

impl Repository for NoRepository {
    fn head(&self, _folder: &str) -> Option<String> {
        None
    }
}
