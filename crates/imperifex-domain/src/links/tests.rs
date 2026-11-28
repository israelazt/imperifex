use super::*;
use crate::interpret::apply;
use crate::sequence::Sequence;
use crate::terminal::Terminal;

fn screen(columns: u16, said: &str) -> Terminal {
    let mut terminal = Terminal::new(columns, 6);
    for character in said.chars() {
        apply(&mut terminal, Sequence::Print(character));
    }
    terminal
}

/// The address of the link on the cell at `column` of the line `line`.
fn on(terminal: &Terminal, line: i64, column: usize) -> Option<String> {
    let spot = Spot {
        line,
        column,
        right_half: false,
    };
    link_at(terminal.screen(), spot).map(|link| link.address)
}

#[test]
fn only_on_the_cells_of_the_address_is_there_a_link() {
    let found = screen(60, "ver https://a.example/x?y=1 y mas");
    let address = Some("https://a.example/x?y=1".to_string());
    assert_eq!(on(&found, 0, 4), address);
    assert_eq!(on(&found, 0, 26), address);
    for column in [0, 3, 27, 30] {
        assert_eq!(on(&found, 0, column), None, "{column}");
    }
}

#[test]
fn what_ends_a_sentence_or_closes_a_bracket_around_it_is_not_part_of_it() {
    for (said, expected) in [
        ("(http://a.example/b).", "http://a.example/b"),
        ("http://a.example/w_(x),", "http://a.example/w_(x)"),
        ("[HTTPS://A.example/].", "HTTPS://A.example/"),
        ("<http://a.example>", "http://a.example"),
        ("\"http://a.example\"!", "http://a.example"),
        ("│http://a.example│", "http://a.example"),
    ] {
        let found = screen(60, said);
        assert_eq!(on(&found, 0, 6).as_deref(), Some(expected), "{said}");
    }
}

#[test]
fn an_address_cut_by_the_end_of_a_row_is_one() {
    let found = screen(12, "x https://a.example/long/path z");
    for (line, column) in [(0, 5), (1, 3), (2, 1)] {
        let address = on(&found, line, column);
        assert_eq!(
            address.as_deref(),
            Some("https://a.example/long/path"),
            "{line}"
        );
    }
}

#[test]
fn files_programs_and_bare_schemes_are_not_links() {
    for said in [
        "file:///C:/Windows/System32/calc.exe",
        r"C:\Windows\System32\calc.exe",
        "ms-settings:display",
        "javascript:alert(1)",
        "https://",
        "ftp://a.example",
    ] {
        let found = screen(60, said);
        let any = (0..said.len()).any(|column| on(&found, 0, column).is_some());
        assert!(!any, "{said}");
    }
}

#[test]
fn only_web_addresses_without_spaces_may_be_opened() {
    assert!(is_web("https://a.example"));
    for no in [
        "https://a b",
        "https://a\nb",
        "file://x",
        " https://a",
        "http://",
    ] {
        assert!(!is_web(no), "{no:?}");
    }
    assert!(!is_web(&format!("https://{}", "a".repeat(3000))));
}
