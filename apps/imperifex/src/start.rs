//! What both programs do before anything else.

/// The settings, and the language of what is printed and shown: the one chosen
/// in them, or the system's. What is wrong with their file is said in it.
pub fn settings() -> (
    imperifex_domain::settings::Settings,
    imperifex_domain::i18n::Language,
    Option<imperifex_app::settings::SettingsService>,
) {
    use imperifex_app::settings::SettingsService;
    use imperifex_domain::i18n::resolve_language;
    use imperifex_domain::ports::SystemLanguage;
    use imperifex_platform::{FileSettingsStore, WindowsLanguage};

    // What was kept before the data folder moved comes along.
    if let Err(error) = imperifex_platform::adopt_old_data() {
        imperifex_domain::log_warn!("{error}");
    }
    let loaded = match FileSettingsStore::in_app_data() {
        Ok(store) => Some(SettingsService::load(Box::new(store))),
        Err(error) => {
            imperifex_domain::log_warn!("no settings: {error}");
            None
        }
    };
    let settings = loaded
        .as_ref()
        .map(|(service, _)| service.settings().clone())
        .unwrap_or_default();
    let language = resolve_language(settings.language, WindowsLanguage.locale().as_deref());
    if let Some(notice) = loaded.as_ref().and_then(|(_, notice)| notice.as_ref()) {
        imperifex_domain::log_warn!("{}", notice.text(language));
    }
    (settings, language, loaded.map(|(service, _)| service))
}
