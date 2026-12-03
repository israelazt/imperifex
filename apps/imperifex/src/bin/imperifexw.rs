//! The same window as `imperifex`, as a program without a console: what the Start
//! menu opens. From a terminal use `imperifex`, which also says what went wrong.

#![forbid(unsafe_code)]
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
#[path = "../start.rs"]
mod start;
#[cfg(windows)]
#[path = "../window/mod.rs"]
mod window;

#[cfg(windows)]
fn main() {
    imperifex_platform::install_stderr_log();
    imperifex_platform::leave_own_folder();
    let (settings, language, store) = start::settings();
    if let Err(error) = window::run(settings, language, store) {
        imperifex_domain::log_error!("{error}");
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {
    imperifex_platform::install_stderr_log();
    imperifex_domain::log_error!("Imperifex does not have an adapter for this system yet.");
    std::process::exit(1);
}
