//! A scene: plain text, one order per line, that says what each tab's shell
//! writes and how the window is set. Empty lines and those that start with `#`
//! say nothing. In what an order is given, `\e` is the escape character.
//!
//! | Order | What it does |
//! |---|---|
//! | `include NAME` | the orders of another scene, here |
//! | `theme dark\|light` | the window's theme |
//! | `integration off` | the shells say nothing of what they are doing |
//! | `history COMMAND` | a command run before, for the editor to suggest |
//! | `tab` | what follows is of one more tab; the first one is the one seen |
//! | `title TEXT` | the title the program sets |
//! | `folder PATH` | where the shell says it is |
//! | `after SECONDS` | this long passes since the shells wrote |
//! | `choose N` | the block in view at this place, from 0, is chosen |
//! | `prompt TEXT` | a prompt, after which the shell waits |
//! | `command TEXT` | the command after the prompt, which starts to run |
//! | `out TEXT` | a line of output |
//! | `done CODE MILLIS` | the command ended |
//! | `fullscreen` | a program takes the whole screen |
//! | `type TEXT` | what is written in the editor of the tab seen |

use std::path::Path;

use imperifex_domain::theme::ThemeChoice;

use super::args::theme;

pub struct Scene {
    pub theme: ThemeChoice,
    pub integration: bool,
    pub history: Vec<String>,
    /// What the shell of each tab writes.
    pub tabs: Vec<String>,
    pub typed: String,
    /// The block to be chosen.
    pub chosen: Option<usize>,
    /// Seconds that pass before the picture.
    pub after: Option<u64>,
}

/// As deep as scenes may include one another.
const DEEPEST: u8 = 4;

/// The scene `name` of `folder`.
pub fn load(folder: &Path, name: &str) -> Result<Scene, String> {
    let mut scene = Scene {
        theme: ThemeChoice::Dark,
        integration: true,
        history: Vec::new(),
        tabs: vec![String::new()],
        typed: String::new(),
        chosen: None,
        after: None,
    };
    scene.read(folder, name, 0)?;
    Ok(scene)
}

impl Scene {
    fn read(&mut self, folder: &Path, name: &str, depth: u8) -> Result<(), String> {
        let path = folder.join(format!("{name}.txt"));
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        for (number, line) in (1..).zip(text.lines()) {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let (order, given) = line.split_once(' ').unwrap_or((line, ""));
            let given = given.replace("\\e", "\x1b");
            let done = match order {
                "include" if depth < DEEPEST => self.read(folder, &given, depth + 1),
                _ => self.obey(order, given),
            };
            done.map_err(|error| format!("{name}.txt:{number}: {error}"))?;
        }
        Ok(())
    }

    fn obey(&mut self, order: &str, given: String) -> Result<(), String> {
        match order {
            "theme" => self.theme = theme(&given)?,
            "integration" if given == "off" => self.integration = false,
            "history" => self.history.push(given),
            "tab" => self.tabs.push(String::new()),
            "type" => self.typed = given,
            "choose" => self.chosen = given.parse().ok(),
            "after" => self.after = given.parse().ok(),
            _ => {
                let written = written(order, &given)
                    .ok_or_else(|| format!("unknown order {order:?} with {given:?}"))?;
                if let Some(tab) = self.tabs.last_mut() {
                    tab.push_str(&written);
                }
            }
        }
        Ok(())
    }
}

/// What a shell writes for an order, with the marks of OSC 133.
fn written(order: &str, given: &str) -> Option<String> {
    Some(match order {
        "title" => format!("\x1b]0;{given}\x07"),
        // The space after the prompt is part of it.
        "prompt" => format!("\x1b]133;A\x07{given} \x1b]133;B\x07"),
        "folder" => format!("\x1b]9;9;{given}\x07"),
        "command" => format!("{given}\r\n\x1b]133;C\x07"),
        "out" => format!("{given}\x1b[0m\r\n"),
        "done" => {
            let (code, millis) = given.split_once(' ')?;
            format!("\x1b]133;D;{code};{millis}\x07")
        }
        "fullscreen" => "\x1b[?1049h\x1b[H".to_string(),
        _ => return None,
    })
}
