//! Imperifex: the program. It creates the real adapters, hands them to the
//! application and prints what it returns. The decisions are not here.
//! See `ARCHITECTURE.md`.

#![forbid(unsafe_code)]

#[cfg(windows)]
mod start;
#[cfg(windows)]
mod window;

#[cfg(windows)]
fn main() {
    use imperifex_app::{Command, Shells, StatusService};
    use imperifex_platform::{install_stderr_log, ConPtyLauncher, SystemClock, VteParser};

    install_stderr_log();
    let args: Vec<String> = std::env::args().skip(1).collect();
    // The version is the same in every language and is asked by whoever installs
    // the program: it is answered without touching the disk.
    let early = Command::parse(&args, imperifex_domain::i18n::Language::Spanish);
    if early == Ok(Command::Version) {
        println!("{}", imperifex_app::command::version_line());
        return;
    }
    // Started from its own folder (a shortcut), the shells would open there.
    imperifex_platform::leave_own_folder();
    let (settings, language, store) = start::settings();
    let command = match Command::parse(&args, language) {
        Ok(command) => command,
        Err(error) => {
            imperifex_domain::log_error!("{error}");
            std::process::exit(2);
        }
    };
    if command == Command::Window {
        if let Err(error) = window::run(settings, language, store) {
            imperifex_domain::log_error!("{error}");
            std::process::exit(1);
        }
        return;
    }
    let status = StatusService::new(SystemClock::new());
    let shells = Shells {
        launcher: &ConPtyLauncher,
        new_parser: &|| Box::new(VteParser::new()),
        clock: &SystemClock::new(),
    };
    let output = command.run(&status, shells, language);
    if !output.text.is_empty() {
        println!("{}", output.text);
    }
    if let Some(notice) = &output.notice {
        imperifex_domain::log_warn!("{notice}");
    }
    std::process::exit(if output.ok { 0 } else { 1 });
}

/// Imperifex only has its system adapters for Windows so far.
#[cfg(not(windows))]
fn main() {
    imperifex_platform::install_stderr_log();
    imperifex_domain::log_error!("Imperifex does not have an adapter for this system yet.");
    std::process::exit(1);
}
