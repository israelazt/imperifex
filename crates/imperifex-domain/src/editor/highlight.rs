//! What of a command is set apart as it is written (P23): the strings and the
//! parameters. Only its characters are looked at: no disk and no `PATH`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Plain,
    /// Between quotes, with them. It may go on over several lines.
    Text,
    /// A word that starts with a dash, such as `-Force` or `--release`.
    Parameter,
}

/// The kind of each character of each of the `lines` of a command.
pub fn kinds(lines: &[String]) -> Vec<Vec<Kind>> {
    let mut quote = None;
    lines.iter().map(|line| of_line(line, &mut quote)).collect()
}

/// Those of one line; `quote` is the one still open, before and after it.
fn of_line(line: &str, quote: &mut Option<char>) -> Vec<Kind> {
    let characters: Vec<char> = line.chars().collect();
    let mut found = Vec::with_capacity(characters.len());
    let (mut starts_word, mut parameter, mut escaped) = (true, false, false);
    for (at, &character) in characters.iter().enumerate() {
        let kind = match *quote {
            Some(open) => {
                if escaped {
                    escaped = false;
                } else if character == '`' && open == '"' {
                    escaped = true;
                } else if character == open {
                    *quote = None;
                }
                Kind::Text
            }
            None if character == '"' || character == '\'' => {
                *quote = Some(character);
                parameter = false;
                Kind::Text
            }
            None if character.is_whitespace() => {
                parameter = false;
                Kind::Plain
            }
            None => {
                let next = characters.get(at + 1);
                let named = next.is_some_and(|&next| next.is_alphabetic() || next == '-');
                parameter |= starts_word && character == '-' && named;
                if parameter {
                    Kind::Parameter
                } else {
                    Kind::Plain
                }
            }
        };
        starts_word = quote.is_none() && character.is_whitespace();
        found.push(kind);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A letter for each character: `.` plain, `t` text, `p` parameter.
    fn marked(lines: &[&str]) -> Vec<String> {
        let lines: Vec<String> = lines.iter().map(ToString::to_string).collect();
        let letter = |kind| match kind {
            Kind::Plain => '.',
            Kind::Text => 't',
            Kind::Parameter => 'p',
        };
        let found = kinds(&lines).into_iter();
        found
            .map(|line| line.into_iter().map(letter).collect())
            .collect()
    }

    #[test]
    fn words_that_start_with_a_dash_are_parameters() {
        assert_eq!(marked(&["ls -la --all"]), ["...ppp.ppppp"]);
        assert_eq!(marked(&["a-b -5 - x"]), [".........."]);
    }

    #[test]
    fn what_is_between_quotes_is_text_even_over_lines() {
        assert_eq!(marked(&["a 'b -c' -d"]), ["..tttttt.pp"]);
        assert_eq!(marked(&["x \"a", "b\" -y"]), ["..tt", "tt.pp"]);
        // A quote after a backtick does not close a double one.
        assert_eq!(marked(&["\"a`\"b\" c"]), ["tttttt.."]);
    }
}
