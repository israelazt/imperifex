//! What was asked of the snapshot.

use std::path::PathBuf;

use imperifex_domain::i18n::Language;
use imperifex_domain::theme::ThemeChoice;

pub struct Args {
    pub scene: String,
    /// Over what the scene says.
    pub theme: Option<ThemeChoice>,
    pub language: Language,
    pub scale: f32,
    /// In logical pixels.
    pub size: (u32, u32),
    pub out: PathBuf,
}

pub fn theme(name: &str) -> Result<ThemeChoice, String> {
    match name {
        "dark" => Ok(ThemeChoice::Dark),
        "light" => Ok(ThemeChoice::Light),
        other => Err(format!("no theme {other:?}: dark or light")),
    }
}

fn size(text: &str) -> Option<(u32, u32)> {
    let (width, height) = text.split_once('x')?;
    let side = |text: &str| text.parse().ok().filter(|side| (1..=8192).contains(side));
    Some((side(width)?, side(height)?))
}

impl Args {
    pub fn parse(given: &[String]) -> Result<Self, String> {
        let mut found = Self {
            scene: "main".into(),
            theme: None,
            language: Language::Spanish,
            scale: 1.0,
            size: (1440, 810),
            out: PathBuf::new(),
        };
        let mut rest = given.iter();
        while let Some(name) = rest.next() {
            let value = rest.next().ok_or_else(|| format!("{name} needs a value"))?;
            let wrong = || format!("{name} does not take {value:?}");
            match name.as_str() {
                "--scene" => found.scene.clone_from(value),
                "--theme" => found.theme = Some(theme(value)?),
                "--language" => {
                    found.language = match value.as_str() {
                        "es" => Language::Spanish,
                        "en" => Language::English,
                        _ => return Err(wrong()),
                    }
                }
                "--scale" => {
                    let scale = value.parse().ok();
                    let scale = scale.filter(|scale| (1.0..=4.0).contains(scale));
                    found.scale = scale.ok_or_else(wrong)?;
                }
                "--size" => found.size = size(value).ok_or_else(wrong)?,
                "--out" => found.out = PathBuf::from(value),
                _ => return Err(format!("unknown argument {name:?}")),
            }
        }
        if found.out.as_os_str().is_empty() {
            return Err("say where the picture goes: --out file.png".into());
        }
        Ok(found)
    }
}
