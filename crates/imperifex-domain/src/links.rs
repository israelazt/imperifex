//! The web addresses of the output (T3.6). What a program writes is not
//! trusted: only addresses of the web are links, never files or other things
//! that opening could run.

use crate::grid::Grid;
use crate::line_text::{line_at, stretch_of};
use crate::selection::{kept, Spot, Stretch};

const SCHEMES: [&str; 2] = ["https://", "http://"];
/// A longer address is not opened.
const LONGEST: usize = 2048;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub address: String,
    /// The cells it takes.
    pub at: Stretch,
}

/// Whether `address` is one that may be opened.
pub fn is_web(address: &str) -> bool {
    let has_more = |scheme: &str| {
        address
            .get(..scheme.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(scheme))
            && address.len() > scheme.len()
    };
    address.len() <= LONGEST
        && SCHEMES.into_iter().any(has_more)
        && !address.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// Whether a character can be part of an address as it is written in a text.
fn belongs(character: char) -> bool {
    let drawn = matches!(character, '\u{2500}'..='\u{259F}');
    !(character.is_whitespace() || character.is_control() || drawn)
        && !"<>\"'`|{}".contains(character)
}

/// How many of `address` are the address: what ends a sentence is not, nor a
/// bracket that closes one opened before it.
fn trimmed(address: &[char]) -> usize {
    let mut end = address.len();
    while end > 0 {
        let last = address[end - 1];
        let open = match last {
            ')' => Some('('),
            ']' => Some('['),
            _ => None,
        };
        let count = |wanted| address[..end].iter().filter(|&&c| c == wanted).count();
        let drop = match open {
            Some(open) => count(last) > count(open),
            None => ".,;:!?".contains(last),
        };
        if !drop {
            break;
        }
        end -= 1;
    }
    end
}

fn starts_at(characters: &[char], at: usize) -> bool {
    SCHEMES.into_iter().any(|scheme| {
        let found = characters.get(at..at + scheme.len());
        found.is_some_and(|found| {
            let pairs = found.iter().zip(scheme.chars());
            pairs.into_iter().all(|(a, b)| a.eq_ignore_ascii_case(&b))
        })
    })
}

/// The link on the cell of `spot`, if there is one.
pub fn link_at(screen: &Grid, spot: Spot) -> Option<Link> {
    let index = kept(screen, spot.line)?;
    let (placed, _) = line_at(screen, index);
    let characters: Vec<char> = placed.iter().map(|one| one.character).collect();
    let under = placed.iter().position(|one| {
        one.line == spot.line && (one.column..one.column + one.width).contains(&spot.column)
    })?;
    // The nearest start at or before the cell whose address reaches it.
    let start = (0..=under).rev().find(|&at| starts_at(&characters, at))?;
    let run = characters[start..]
        .iter()
        .take_while(|&&c| belongs(c))
        .count();
    let end = start + trimmed(&characters[start..start + run]);
    if under >= end {
        return None;
    }
    let address: String = characters[start..end].iter().collect();
    let at = stretch_of(&placed, start, end)?;
    is_web(&address).then_some(Link { address, at })
}

#[cfg(test)]
mod tests;
