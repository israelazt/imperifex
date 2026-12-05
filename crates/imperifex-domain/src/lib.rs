//! The rules and the data of Imperifex. No Windows, no threads, no disk, no
//! network: the system is reached only through the traits in [`ports`].
//! See `ARCHITECTURE.md`.

#![forbid(unsafe_code)]

pub mod atlas;
pub mod blocks;
pub mod box_drawing;
pub mod command_history;
pub mod command_line;
pub mod commands;
pub mod completion;
pub mod draw;
pub mod editor;
pub mod example;
pub mod font;
pub mod grid;
pub mod i18n;
pub mod input;
pub mod integration;
pub mod interpret;
pub mod line_text;
pub mod links;
pub mod log;
pub mod logo;
pub mod mouse;
pub mod mouse_report;
pub mod paste;
pub mod picture;
pub mod png;
pub mod ports;
pub mod processes;
pub mod prompt_icon;
pub mod repository;
pub mod resize_wait;
pub mod row_gaps;
pub mod scale;
pub mod scrollback;
pub mod search;
pub mod selection;
pub mod sequence;
pub mod settings;
pub mod settings_page;
pub mod shell;
pub mod shell_state;
pub mod space;
pub mod tab_name;
pub mod terminal;
pub mod theme;
pub mod toast;
pub mod type_style;
pub mod view;
pub mod zoom;
