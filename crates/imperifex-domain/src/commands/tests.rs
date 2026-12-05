use super::*;

fn of(character: &str, ctrl: bool, shift: bool) -> Option<Command> {
    Command::of(Key::Character(character), ctrl, shift, false)
}

#[test]
fn each_key_asks_for_what_it_always_did() {
    use Command::*;
    assert_eq!(of("v", true, false), Some(Paste));
    assert_eq!(of("V", true, true), Some(Paste));
    assert_eq!(of("c", true, true), Some(Copy));
    assert_eq!(of("c", true, false), None, "Ctrl+C is the program's");
    assert_eq!(of("T", true, true), Some(NewTab));
    assert_eq!(of("t", true, false), None);
    assert_eq!(of("=", true, true), Some(ZoomIn));
    assert_eq!(of(",", true, false), Some(Settings));
    assert_eq!(of("v", false, false), None);
    // With AltGr a key writes.
    assert_eq!(Command::of(Key::Character("e"), true, true, true), None);
    let named = |key, ctrl, shift| Command::of(Key::Named(key), ctrl, shift, false);
    assert_eq!(named(NamedKey::Tab, true, false), Some(NextTab));
    assert_eq!(named(NamedKey::Tab, true, true), Some(PreviousTab));
    assert_eq!(named(NamedKey::Tab, false, false), None);
    assert_eq!(named(NamedKey::Insert, false, true), Some(Paste));
    assert_eq!(named(NamedKey::Insert, true, false), Some(Copy));
    assert_eq!(named(NamedKey::PageUp, false, true), Some(PageBack));
    assert_eq!(named(NamedKey::PageUp, false, false), None);
}

#[test]
fn every_command_has_a_name_and_keys_that_ask_for_it() {
    for command in Command::ALL {
        for language in [Language::Spanish, Language::English] {
            assert!(!command.name(language).is_empty());
            assert!(!command.shortcut(language).is_empty(), "{command:?}");
        }
        let chord = &command.chords()[0];
        let held = |held: Held| held == Held::Yes;
        let found = Command::of(chord.key, held(chord.ctrl), held(chord.shift), false);
        assert_eq!(found, Some(command));
    }
    assert_eq!(Command::NewTab.shortcut(Language::Spanish), "Ctrl+Mayús+T");
    assert_eq!(Command::PageBack.shortcut(Language::English), "Shift+PgUp");
    assert_eq!(
        Command::PreviousTab.shortcut(Language::English),
        "Ctrl+Shift+Tab"
    );
}

#[test]
fn some_need_something_to_work_on() {
    let alone = State {
        tabs: 1,
        ..State::default()
    };
    assert!(!Command::NextTab.available(alone));
    assert!(!Command::Copy.available(alone));
    assert!(!Command::ToggleEditor.available(alone));
    assert!(Command::NewTab.available(alone));
}
