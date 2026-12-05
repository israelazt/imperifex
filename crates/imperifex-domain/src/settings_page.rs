//! The settings screen (T3.5): its rows, what each says and what changing one
//! makes of the settings. Each row goes through its choices one at a time, one
//! way or the other, and around.

use crate::i18n::{fill, text, Language, LanguageChoice, Text};
use crate::settings::{Settings, FONT_SIZES, GRID_FONT, LINE_HEIGHTS};
use crate::theme::ThemeChoice;

/// The monospaced fonts offered, if they are installed.
pub const FONTS: [&str; 9] = [
    GRID_FONT,
    "Cascadia Mono",
    "Cascadia Code",
    "Consolas",
    "JetBrains Mono",
    "Fira Mono",
    "Source Code Pro",
    "Lucida Console",
    "Courier New",
];

/// What a setting is chosen among, besides what is fixed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Choices {
    /// The families of [`FONTS`] that are installed.
    pub fonts: Vec<String>,
    /// The installed shells: how the settings name each and how it is shown.
    pub shells: Vec<(String, String)>,
}

/// A row of the screen, from the top down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Theme,
    Language,
    Font,
    FontSize,
    Shell,
    Contrast,
    Integration,
    Editor,
    Changes,
    LineHeight,
}

impl Field {
    pub const ALL: [Self; 10] = [
        Self::Theme,
        Self::Language,
        Self::Font,
        Self::FontSize,
        Self::Shell,
        Self::Contrast,
        Self::Integration,
        Self::Editor,
        Self::Changes,
        Self::LineHeight,
    ];

    pub fn label(self, language: Language) -> &'static str {
        let key = match self {
            Self::Theme => Text::SettingTheme,
            Self::Language => Text::SettingLanguage,
            Self::Font => Text::SettingFont,
            Self::FontSize => Text::SettingFontSize,
            Self::Shell => Text::SettingShell,
            Self::Contrast => Text::SettingContrast,
            Self::Integration => Text::SettingIntegration,
            Self::Editor => Text::SettingEditor,
            Self::Changes => Text::SettingChanges,
            Self::LineHeight => Text::SettingLineHeight,
        };
        text(language, key)
    }

    /// What the row shows for what is chosen.
    pub fn value(self, settings: &Settings, choices: &Choices, language: Language) -> String {
        let said = |key| text(language, key).to_string();
        let yes_or_no = |on| said(if on { Text::Yes } else { Text::No });
        match self {
            Self::Theme => said(match settings.theme {
                ThemeChoice::System => Text::LikeTheSystem,
                ThemeChoice::Dark => Text::ThemeDark,
                ThemeChoice::Light => Text::ThemeLight,
            }),
            Self::Language => match settings.language {
                LanguageChoice::System => said(Text::LikeTheSystem),
                LanguageChoice::Spanish => said(Text::SpanishName),
                LanguageChoice::English => said(Text::EnglishName),
            },
            Self::Font => settings.font.family.clone(),
            Self::FontSize => fill(language, Text::Points, &[&settings.font.size]),
            Self::Shell => match &settings.shell {
                None => said(Text::ShellAutomatic),
                Some(chosen) => {
                    let known = choices.shells.iter().find(|(id, _)| id == chosen);
                    known.map_or_else(|| chosen.clone(), |(_, name)| name.clone())
                }
            },
            Self::Contrast => yes_or_no(settings.adjust_contrast),
            Self::Integration => yes_or_no(settings.shell_integration),
            Self::Editor => yes_or_no(settings.command_editor),
            Self::Changes => yes_or_no(settings.git_changes),
            Self::LineHeight => {
                let written = format!("{:.1}", settings.font.line_height);
                match language {
                    Language::Spanish => written.replace('.', ","),
                    Language::English => written,
                }
            }
        }
    }

    /// The settings with the row's next choice, or the one before.
    pub fn change(self, settings: &Settings, choices: &Choices, forward: bool) -> Settings {
        let mut changed = settings.clone();
        match self {
            Self::Theme => {
                use ThemeChoice::{Dark, Light, System};
                changed.theme = turn(&[System, Dark, Light], &settings.theme, forward);
            }
            Self::Language => {
                use LanguageChoice::{English, Spanish, System};
                let all = [System, Spanish, English];
                changed.language = turn(&all, &settings.language, forward);
            }
            Self::Font => {
                // One chosen by hand in the file stays among them.
                let mut all = choices.fonts.clone();
                if !all.contains(&settings.font.family) {
                    all.push(settings.font.family.clone());
                }
                changed.font.family = turn(&all, &settings.font.family, forward);
            }
            Self::FontSize => changed.font.size = next_size(settings.font.size, forward),
            Self::Shell => {
                let mut all: Vec<Option<String>> = vec![None];
                all.extend(choices.shells.iter().map(|(id, _)| Some(id.clone())));
                if !all.contains(&settings.shell) {
                    all.push(settings.shell.clone());
                }
                changed.shell = turn(&all, &settings.shell, forward);
            }
            Self::Contrast => changed.adjust_contrast = !settings.adjust_contrast,
            Self::Integration => changed.shell_integration = !settings.shell_integration,
            Self::Editor => changed.command_editor = !settings.command_editor,
            Self::Changes => changed.git_changes = !settings.git_changes,
            Self::LineHeight => {
                changed.font.line_height = next_line_height(settings.font.line_height, forward);
            }
        }
        changed
    }
}

/// A tenth more or less, from a whole one, stopping at the ends.
fn next_line_height(times: f32, forward: bool) -> f32 {
    let tenths = f64::from(times) * 10.0;
    // What a tenth written in an `f32` is off by must not count as a part.
    let near = (tenths - tenths.round()).abs() < 0.001;
    let tenths = if near { tenths.round() } else { tenths };
    let wanted = if forward {
        tenths.floor() + 1.0
    } else {
        tenths.ceil() - 1.0
    };
    // Between 1 and 2, which an `f32` holds.
    (wanted / 10.0).clamp(*LINE_HEIGHTS.start(), *LINE_HEIGHTS.end()) as f32
}

/// The one after `current` in `all`, or before it, going around; the first if
/// it is not one of them.
fn turn<T: Clone + PartialEq>(all: &[T], current: &T, forward: bool) -> T {
    let count = all.len();
    let at = all.iter().position(|one| one == current);
    let next = match at {
        Some(at) if forward => (at + 1) % count,
        Some(at) => (at + count - 1) % count,
        None => 0,
    };
    all.get(next).unwrap_or(current).clone()
}

/// A point more or less, from a whole one, within the sizes a font can have.
/// It stops at the ends: going around would jump from the largest to the
/// smallest.
pub(crate) fn next_size(size: f32, forward: bool) -> f32 {
    let step = if forward { 1.0 } else { -1.0 };
    let from = if forward { size.floor() } else { size.ceil() };
    let wanted = f64::from(from + step);
    // Between 6 and 72, which an `f32` holds.
    wanted.clamp(*FONT_SIZES.start(), *FONT_SIZES.end()) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choices() -> Choices {
        Choices {
            fonts: vec!["Iosevka Charon Mono".into(), "Consolas".into()],
            shells: vec![
                ("powershell".into(), "Windows PowerShell".into()),
                ("cmd".into(), "Command Prompt".into()),
            ],
        }
    }

    /// What a row shows after each of `times` changes.
    fn through(field: Field, start: &Settings, forward: bool, times: usize) -> Vec<String> {
        let mut settings = start.clone();
        (0..times)
            .map(|_| {
                settings = field.change(&settings, &choices(), forward);
                field.value(&settings, &choices(), Language::English)
            })
            .collect()
    }

    #[test]
    fn each_row_goes_through_its_choices_both_ways_and_around() {
        let from = Settings::default();
        let theme = through(Field::Theme, &from, true, 3);
        assert_eq!(theme, ["Dark", "Light", "System"]);
        assert_eq!(through(Field::Theme, &from, false, 1), ["Light"]);
        let language = through(Field::Language, &from, true, 2);
        assert_eq!(language, ["Español (Latinoamérica)", "English"]);
        let shell = through(Field::Shell, &from, true, 3);
        assert_eq!(shell, ["Windows PowerShell", "Command Prompt", "Automatic"]);
        let font = through(Field::Font, &from, true, 2);
        assert_eq!(font, ["Consolas", "Iosevka Charon Mono"]);
        assert_eq!(through(Field::Contrast, &from, true, 2), ["No", "Yes"]);
    }

    #[test]
    fn a_font_or_shell_written_by_hand_is_kept_among_the_choices() {
        let mut from = Settings::default();
        from.font.family = "My Font".into();
        from.shell = Some("nu.exe".into());
        let font = through(Field::Font, &from, true, 3);
        assert_eq!(font[0], "Iosevka Charon Mono");
        let value = Field::Shell.value(&from, &choices(), Language::English);
        assert_eq!(value, "nu.exe");
        assert_eq!(through(Field::Shell, &from, true, 1), ["Automatic"]);
    }

    #[test]
    fn the_size_moves_a_point_and_stops_at_its_ends() {
        let sized = |size| {
            let mut settings = Settings::default();
            settings.font.size = size;
            settings
        };
        let size = |from, forward| {
            let changed = Field::FontSize.change(&sized(from), &choices(), forward);
            changed.font.size
        };
        let found = [
            size(12.0, true),
            size(12.5, false),
            size(72.0, true),
            size(6.0, false),
        ];
        assert_eq!(found, [13.0, 12.0, 72.0, 6.0]);
    }

    #[test]
    fn the_line_height_moves_a_tenth_and_stops_at_its_ends() {
        let mut from = Settings::default();
        let up = through(Field::LineHeight, &from, true, 6);
        assert_eq!(up, ["1.6", "1.7", "1.8", "1.9", "2.0", "2.0"]);
        assert_eq!(
            through(Field::LineHeight, &from, false, 6)[4..],
            ["1.0", "1.0"]
        );
        from.font.line_height = 1.25;
        let changed = |forward| Field::LineHeight.change(&from, &choices(), forward);
        assert_eq!(changed(true).font.line_height, 1.3);
        assert_eq!(changed(false).font.line_height, 1.2);
        let spanish = Field::LineHeight.value(&from, &choices(), Language::Spanish);
        assert!(spanish.contains(','), "{spanish}");
    }

    #[test]
    fn every_row_has_its_words_in_both_languages_and_changes_something() {
        let from = Settings::default();
        for field in Field::ALL {
            for language in Language::ALL {
                assert!(!field.label(language).is_empty());
                assert!(!field.value(&from, &choices(), language).is_empty());
            }
            assert_ne!(field.change(&from, &choices(), true), from, "{field:?}");
        }
    }
}
