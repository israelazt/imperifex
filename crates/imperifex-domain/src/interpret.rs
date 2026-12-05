//! What each sequence does to the terminal. What is not known here is ignored:
//! a program may write anything.

mod csi;
mod modes;
mod sgr;

use crate::grid::Grid;
use crate::sequence::Sequence;
use crate::terminal::Terminal;

pub fn apply(terminal: &mut Terminal, sequence: Sequence<'_>) {
    match sequence {
        Sequence::Print(character) => terminal.screen_mut().print(character),
        Sequence::Control(byte) => control(terminal.screen_mut(), byte),
        Sequence::Csi {
            params,
            intermediates,
            action,
        } => match intermediates {
            [] => csi::apply(terminal, params, action),
            [b'?'] => modes::private(terminal, params, action),
            // With any other marker the letter means something else.
            _ => {}
        },
        Sequence::Esc {
            intermediates: [],
            action,
        } => esc(terminal, action),
        Sequence::Osc([code, letter, more @ ..]) if *code == b"133" => {
            terminal.mark(letter, more);
        }
        Sequence::Osc([code, name @ ..]) if *code == b"0" || *code == b"2" => {
            terminal.title = title_named(name);
        }
        Sequence::Osc([code, kind, path @ ..]) if *code == b"9" && *kind == b"9" => {
            terminal.folder = folder_named(path);
        }
        Sequence::Osc([code, url @ ..]) if *code == b"7" => {
            terminal.folder = folder_of_url(url);
        }
        Sequence::Esc { .. } | Sequence::Osc(_) => {}
    }
}

/// More of a title than this is of no use, and what a program writes is not
/// trusted.
const LONGEST_TITLE: usize = 256;

/// The title of an OSC 0 or 2, which was cut at each `;` it had, without
/// control characters; an empty one is none.
fn title_named(parts: &[&[u8]]) -> Option<String> {
    let title = String::from_utf8_lossy(&parts.join(&b';')).into_owned();
    let title: String = title
        .chars()
        .filter(|character| !character.is_control())
        .take(LONGEST_TITLE)
        .collect();
    let title = title.trim();
    (!title.is_empty()).then(|| title.to_string())
}

/// The path of an OSC 9;9, which was cut at each `;` it had. Some programs
/// quote it.
fn folder_named(parts: &[&[u8]]) -> Option<String> {
    let path = String::from_utf8_lossy(&parts.join(&b';')).into_owned();
    let path = path.trim_matches('"');
    (!path.is_empty()).then(|| path.to_string())
}

/// The path of an OSC 7, a `file://` address with its host and with some bytes
/// written as `%` and two digits. A path of Windows comes as `/C:/…`.
fn folder_of_url(parts: &[&[u8]]) -> Option<String> {
    let url = parts.join(&b';');
    let after = url.strip_prefix(b"file://")?;
    let from = after.iter().position(|&byte| byte == b'/')?;
    let path = String::from_utf8(unescaped(&after[from..])).ok()?;
    if path.chars().any(char::is_control) {
        return None;
    }
    let drive = path.as_bytes().get(2) == Some(&b':');
    Some(if drive {
        path[1..].replace('/', "\\")
    } else {
        path
    })
}

fn unescaped(written: &[u8]) -> Vec<u8> {
    let mut found = Vec::with_capacity(written.len());
    let mut at = 0;
    while let Some(&byte) = written.get(at) {
        let digits = written.get(at + 1..at + 3).filter(|_| byte == b'%');
        let value = digits
            .and_then(|digits| std::str::from_utf8(digits).ok())
            .and_then(|digits| u8::from_str_radix(digits, 16).ok());
        found.push(value.unwrap_or(byte));
        at += if value.is_some() { 3 } else { 1 };
    }
    found
}

fn control(screen: &mut Grid, byte: u8) {
    match byte {
        0x08 => screen.backspace(),
        0x09 => screen.tab(),
        // Line feed, vertical tab and form feed.
        0x0A..=0x0C => screen.line_feed(),
        0x0D => screen.carriage_return(),
        _ => {}
    }
}

fn esc(terminal: &mut Terminal, action: u8) {
    let screen = terminal.screen_mut();
    match action {
        b'D' => screen.line_feed(),
        b'E' => {
            screen.carriage_return();
            screen.line_feed();
        }
        b'M' => screen.reverse_line_feed(),
        b'7' => screen.save_cursor(),
        b'8' => screen.restore_cursor(),
        b'c' => terminal.reset(),
        _ => {}
    }
}

#[cfg(test)]
mod tests;
