//! Finding a command by what is typed of its name: the start of it, the first
//! letters of its words or a piece of it. Capitals and accents are alike.

/// How well `query` finds `name`: the less the better; `None` if it does not.
pub fn score(query: &str, name: &str) -> Option<u8> {
    let (query, name) = (plain(query), plain(name));
    let query = query.trim();
    if query.is_empty() || name.starts_with(query) {
        return Some(0);
    }
    let words = || name.split_whitespace();
    if words().any(|word| word.starts_with(query)) {
        return Some(1);
    }
    // The first letters of some of its words, in order.
    let mut initials = words().filter_map(|word| word.chars().next());
    let typed = query.chars().filter(|c| !c.is_whitespace());
    if typed.clone().all(|c| initials.any(|initial| initial == c)) {
        return Some(2);
    }
    name.contains(query).then_some(3)
}

/// In small letters and without the marks of Spanish.
fn plain(text: &str) -> String {
    let bare = |character| match character {
        'á' => 'a',
        'é' => 'e',
        'í' => 'i',
        'ó' => 'o',
        'ú' | 'ü' => 'u',
        'ñ' => 'n',
        other => other,
    };
    text.chars()
        .flat_map(char::to_lowercase)
        .map(bare)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_start_wins_over_a_word_the_initials_and_a_piece() {
        let name = "Cerrar la pestaña";
        assert_eq!(score("", name), Some(0));
        assert_eq!(score("cerr", name), Some(0));
        assert_eq!(score("PESTANA", name), Some(1));
        assert_eq!(score("clp", name), Some(2));
        assert_eq!(score("cp", name), Some(2));
        assert_eq!(score("rra", name), Some(3));
        assert_eq!(score("pc", name), None, "out of order");
        assert_eq!(score("zz", name), None);
    }
}
