//! The adapters of Imperifex: they implement the ports of `imperifex-domain`.
//! Nothing here knows the application. Calls to the system live in
//! `#[cfg(windows)]` modules; decoding what the system returns is plain code,
//! tested everywhere.

#[cfg(windows)]
mod appearance;
#[cfg(windows)]
mod clipboard;
mod clock;
mod data_folder;
mod folders;
mod git_status;
mod history_file;
#[cfg(any(windows, test))]
mod instances;
mod language;
#[cfg(windows)]
mod links;
#[cfg(windows)]
mod local_time;
mod log_console;
mod parser;
mod programs;
#[cfg(windows)]
mod pty;
#[cfg(windows)]
mod render;
mod repository;
#[cfg(windows)]
mod running;
mod settings_file;
mod start_folder;
#[cfg(windows)]
mod text;
#[cfg(windows)]
mod wsl;

#[cfg(windows)]
pub use appearance::WindowsAppearance;
#[cfg(windows)]
pub use clipboard::WindowsClipboard;
pub use clock::SystemClock;
pub use data_folder::{adopt_old_data, data_folder};
pub use folders::DiskFolders;
pub use git_status::GitStatus;
pub use history_file::FileCommandHistory;
#[cfg(windows)]
pub use language::WindowsLanguage;
#[cfg(windows)]
pub use links::WindowsLinks;
#[cfg(windows)]
pub use local_time::WindowsLocalTime;
pub use log_console::install_stderr_log;
pub use parser::VteParser;
pub use programs::PathPrograms;
#[cfg(windows)]
pub use pty::ConPtyLauncher;
#[cfg(windows)]
pub use render::{snapshot, D3dRenderer};
pub use repository::GitFiles;
#[cfg(windows)]
pub use running::WindowsProcesses;
pub use settings_file::FileSettingsStore;
pub use start_folder::leave_own_folder;
#[cfg(windows)]
pub use text::DirectWriteText;
