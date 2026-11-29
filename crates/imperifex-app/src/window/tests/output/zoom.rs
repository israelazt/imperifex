//! The zoom of the grid's letters inside the window.

use imperifex_domain::view::Action;
use imperifex_domain::zoom::ZoomStep;

use super::*;
use crate::settings::SettingsService;
use crate::testing::FakeStore;

fn points(core: &Core) -> f32 {
    core.font_points()
}

#[test]
fn the_grid_is_drawn_with_the_size_zoomed_to_and_reset_gives_the_settings_one() {
    let (mut core, _) = running(says("hi"));
    read(&mut core);
    assert_eq!(core.zoom(ZoomStep::In), [WindowCommand::Redraw]);
    assert_eq!(points(&core), 13.0);
    let damage = core.take_damage();
    let letters = core.picture(&damage).expect("a picture").letters;
    assert!((letters - 13.0 * 96.0 / 72.0).abs() < 0.001, "{letters}");
    assert_eq!(core.zoom(ZoomStep::Reset), [WindowCommand::Redraw]);
    assert_eq!(points(&core), 12.0);
    assert_eq!(core.zoom(ZoomStep::Reset), []);
}

#[test]
fn zooming_is_not_written_to_the_settings_and_changing_the_size_there_ends_it() {
    let (mut core, _) = running(says("hi"));
    let store = FakeStore::default();
    let (service, _) = SettingsService::load(Box::new(store.clone()));
    core.keep_settings(service);
    core.zoom(ZoomStep::In);
    core.zoom(ZoomStep::In);
    assert!(store.written.borrow().saved.is_empty());
    core.open_settings();
    // The settings screen shows its own size, and is not zoomed over.
    assert_eq!(core.zoom(ZoomStep::In), []);
    let shown = core.model().settings.expect("open").rows[3].value.clone();
    assert!(shown.contains("12"), "{shown}");
    // Another row leaves the zoom as it was.
    core.apply(Action::ChangeSetting {
        row: 5,
        forward: true,
    });
    assert_eq!(points(&core), 14.0);
    core.apply(Action::ChangeSetting {
        row: 3,
        forward: true,
    });
    assert_eq!(points(&core), 13.0);
    let saved = store.written.borrow().saved.last().cloned();
    assert!(saved.expect("saved").contains("\"size\": 13.0"));
}

#[test]
fn ctrl_and_the_wheel_zoom_unless_the_program_asked_for_the_mouse() {
    let (mut core, launcher) = running(says("hi"));
    read(&mut core);
    draw(&mut core);
    assert_eq!(core.wheel(1.0, (100, 100), true), [WindowCommand::Redraw]);
    assert_eq!(points(&core), 13.0);
    assert!(launcher.asked.borrow().written.is_empty());
    core.ask_for_the_mouse(MouseTracking::Clicks);
    core.wheel(1.0, (100, 100), true);
    assert_eq!(points(&core), 13.0);
    assert!(launcher.asked.borrow().written.starts_with(b"\x1b[<64;"));
}
