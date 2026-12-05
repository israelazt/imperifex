//! The settings screen inside the window.

use imperifex_domain::input::{KeyInput, NamedKey};
use imperifex_domain::view::Action;

use super::*;
use crate::settings::SettingsService;
use crate::testing::FakeStore;

/// A window whose shell opened and whose settings are kept in memory.
fn window() -> (Core, FakeLauncher, FakeStore) {
    window_keeping(FakeStore::default())
}

fn window_keeping(store: FakeStore) -> (Core, FakeLauncher, FakeStore) {
    let (mut core, launcher) = running(says("hola"));
    let (service, _) = SettingsService::load(Box::new(store.clone()));
    core.keep_settings(service);
    core.offer(
        vec!["Iosevka Charon Mono".into(), "Consolas".into()],
        Some("es-MX".into()),
    );
    core.open_settings();
    (core, launcher, store)
}

fn key(key: NamedKey) -> KeyInput {
    KeyInput {
        key: Some(key),
        ..KeyInput::default()
    }
}

fn row(core: &Core, at: usize) -> (String, String) {
    let view = core.model().settings.expect("open");
    (view.rows[at].label.clone(), view.rows[at].value.clone())
}

fn saved(store: &FakeStore) -> String {
    let written = store.written.borrow();
    written.saved.last().cloned().unwrap_or_default()
}

#[test]
fn while_it_is_open_it_takes_the_outputs_place_and_the_keys() {
    let (mut core, launcher, _) = window();
    read(&mut core);
    let damage = Default::default();
    assert!(core.picture(&damage).is_none());
    assert!(core.model().blocks.is_empty() && core.model().editor.is_none());
    let typed = KeyInput {
        text: Some("x".into()),
        ..KeyInput::default()
    };
    assert_eq!(core.typed(&typed), []);
    assert_eq!(core.paste(), []);
    assert_eq!(core.wheel(1.0, (100, 100), false), []);
    assert!(launcher.asked.borrow().written.is_empty());
    assert_eq!(core.typed(&key(NamedKey::Escape)), [WindowCommand::Redraw]);
    assert_eq!(core.model().settings, None);
    assert!(core.picture(&damage).is_some());
}

#[test]
fn the_theme_changes_at_once_and_is_remembered() {
    let (mut core, _, store) = window();
    let before = core.model().palette;
    // The test's window starts dark.
    assert_eq!(row(&core, 0).1, "Dark");
    core.typed(&key(NamedKey::Right));
    assert_eq!(row(&core, 0).1, "Light");
    assert!(core.model().palette != before);
    assert!(saved(&store).contains("\"theme\": \"light\""));
}

#[test]
fn the_language_changes_the_screen_at_once() {
    let (mut core, _, store) = window();
    core.typed(&key(NamedKey::Down));
    core.typed(&key(NamedKey::Right));
    let expected = ("Idioma".to_string(), "Español (Latinoamérica)".to_string());
    assert_eq!(row(&core, 1), expected);
    assert_eq!(row(&core, 0).0, "Tema");
    assert!(saved(&store).contains("\"language\": \"spanish\""));
}

#[test]
fn another_family_asks_the_program_for_its_letters_and_another_size_does_not() {
    let (mut core, _, _) = window();
    let change = |row| Action::ChangeSetting { row, forward: true };
    assert_eq!(
        core.apply(change(2)),
        [WindowCommand::Redraw, WindowCommand::ChangeFont]
    );
    assert_eq!(core.font_family(), "Consolas");
    assert_eq!(core.apply(change(3)), [WindowCommand::Redraw]);
    assert!((core.font_points() - 13.0).abs() < 0.001);
}

#[test]
fn the_shell_chosen_is_the_one_a_new_tab_opens_and_that_closes_the_screen() {
    let (mut core, launcher, _) = window();
    // Automatic, then the first of the four profiles.
    core.apply(Action::ChangeSetting {
        row: 4,
        forward: true,
    });
    core.new_tab(
        &Start {
            launcher: &launcher,
            new_parser: &fake_parser,
            wake: no_wake(),
        },
        None,
    );
    assert_eq!(core.model().settings, None);
    let started = launcher.asked.borrow().started.clone();
    assert_eq!(
        started.last().map(|found| found.0.as_str()),
        Some("pwsh.exe")
    );
}

#[test]
fn what_cannot_be_saved_is_said_and_still_applies() {
    let (mut core, _, _) = window_keeping(FakeStore {
        save_fails: true,
        ..FakeStore::default()
    });
    core.typed(&key(NamedKey::Right));
    let view = core.model().settings.expect("open");
    let warning = view.warning.expect("said");
    assert!(warning.starts_with("It was not saved:"), "{warning}");
    assert_eq!(row(&core, 0).1, "Light");
}

#[test]
fn going_to_a_tab_closes_it() {
    let (mut core, _, _) = window();
    assert_eq!(core.apply(Action::SelectTab(0)), [WindowCommand::Redraw]);
    assert_eq!(core.model().settings, None);
}
