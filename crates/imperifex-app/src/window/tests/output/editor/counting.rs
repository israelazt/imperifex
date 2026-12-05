//! The changes of the repository, asked once for each prompt (P18).

use std::cell::RefCell;
use std::rc::Rc;

use imperifex_domain::ports::ChangeCounts;

use super::*;
use crate::testing::FakeHistory;

type Answers = Vec<(String, Option<u32>)>;

#[derive(Clone, Default)]
struct Counts {
    asked: Rc<RefCell<Vec<String>>>,
    answers: Rc<RefCell<Answers>>,
}

impl ChangeCounts for Counts {
    fn ask(&mut self, folder: &str) {
        self.asked.borrow_mut().push(folder.into());
    }

    fn heard(&mut self) -> Answers {
        self.answers.borrow_mut().drain(..).collect()
    }
}

fn counting(settings: Settings) -> (Core, Counts) {
    let (mut core, _) = window(&FakeHistory::default(), settings);
    let counts = Counts::default();
    core.use_change_counts(Box::new(counts.clone()));
    wait(&mut core);
    let tab = core.output.tab_mut().expect("a shell");
    tab.terminal_mut().folder = Some("C:\\repo".into());
    (core, counts)
}

#[test]
fn the_changes_are_asked_once_for_a_prompt_and_never_while_writing() {
    let (mut core, counts) = counting(powershell());
    core.look_at_folders();
    core.look_at_folders();
    core.typed(&typed("g"));
    assert_eq!(*counts.asked.borrow(), ["C:\\repo"]);
    counts
        .answers
        .borrow_mut()
        .push(("C:\\repo".into(), Some(2)));
    assert_eq!(core.changes_heard(), [WindowCommand::Redraw]);
    let editor = core.model().editor.expect("the editor");
    assert_eq!(editor.changes, Some(2));
    // Too slow, or no repository any more: nothing is said.
    counts.answers.borrow_mut().push(("C:\\repo".into(), None));
    assert_eq!(core.changes_heard(), [WindowCommand::Redraw]);
    assert_eq!(core.model().editor.expect("the editor").changes, None);
}

#[test]
fn turned_off_in_the_settings_nothing_is_asked() {
    let (mut core, counts) = counting(Settings {
        git_changes: false,
        ..powershell()
    });
    core.look_at_folders();
    assert!(counts.asked.borrow().is_empty());
}
