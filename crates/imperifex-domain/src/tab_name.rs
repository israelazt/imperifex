//! Writing a tab's name (T8.2): what the field takes, and what accepting it
//! does to the name the tab shows.

/// A name is at most this many characters.
const LONGEST: usize = 64;

/// What accepting the field does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Renamed {
    /// Nothing changed: the tab's name stays as it was, chosen or not.
    Keep,
    /// The tab goes back to the name its program gives it.
    Automatic,
    Named(String),
}

/// The field where a name is written. The cursor is always at its end.
#[derive(Debug, Clone)]
pub struct NameField {
    text: String,
    /// All of it is selected: what is written takes its place.
    selected: bool,
    /// The name it started with.
    started: String,
}

impl NameField {
    pub fn new(current: &str) -> Self {
        Self {
            text: current.into(),
            selected: true,
            started: current.into(),
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn is_selected(&self) -> bool {
        self.selected
    }

    /// What a key writes. One that writes a control character writes nothing.
    pub fn write(&mut self, written: &str) {
        if written.is_empty() || written.chars().any(char::is_control) {
            return;
        }
        if std::mem::take(&mut self.selected) {
            self.text.clear();
        }
        let room = LONGEST.saturating_sub(self.text.chars().count());
        self.text.extend(written.chars().take(room));
    }

    /// A paste writes its first line.
    pub fn paste(&mut self, pasted: &str) {
        let line = pasted.lines().next().unwrap_or_default();
        let clean: String = line.chars().filter(|c| !c.is_control()).collect();
        self.write(&clean);
    }

    /// Deletes the last character, or all of it while it is selected.
    pub fn delete(&mut self) {
        if std::mem::take(&mut self.selected) {
            self.text.clear();
        } else {
            self.text.pop();
        }
    }

    pub fn accept(&self) -> Renamed {
        if self.text == self.started {
            return Renamed::Keep;
        }
        match self.text.trim() {
            "" => Renamed::Automatic,
            name => Renamed::Named(name.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_takes_the_place_of_the_selected_name_and_then_goes_after() {
        let mut field = NameField::new("PowerShell");
        assert!(field.is_selected());
        field.write("á");
        field.write("rbol");
        assert_eq!((field.text(), field.is_selected()), ("árbol", false));
        field.delete();
        assert_eq!(field.accept(), Renamed::Named("árbo".into()));
    }

    #[test]
    fn deleting_the_selected_name_empties_it_and_empty_goes_back_to_automatic() {
        let mut field = NameField::new("PowerShell");
        field.delete();
        assert_eq!((field.text(), field.accept()), ("", Renamed::Automatic));
        field.write("   ");
        assert_eq!(field.accept(), Renamed::Automatic);
    }

    #[test]
    fn accepting_what_did_not_change_does_not_fix_the_name() {
        let mut field = NameField::new("dos");
        assert_eq!(field.accept(), Renamed::Keep);
        field.write("do");
        field.write("s");
        assert_eq!(field.accept(), Renamed::Keep);
    }

    #[test]
    fn control_characters_are_not_written_and_a_paste_is_its_first_line() {
        let mut field = NameField::new("x");
        field.write("\u{3}");
        field.write("");
        assert!(field.is_selected());
        field.paste("uno\tdos\r\ntres");
        assert_eq!(field.text(), "unodos");
        field.paste("\nnada");
        assert_eq!(field.text(), "unodos");
    }

    #[test]
    fn a_name_has_at_most_64_characters_and_its_ends_are_trimmed() {
        let mut field = NameField::new("x");
        field.paste(&"ñ".repeat(100));
        assert_eq!(field.text().chars().count(), 64);
        field.write("más");
        assert_eq!(field.text().chars().count(), 64);
        let mut spaced = NameField::new("x");
        spaced.write("  api  ");
        assert_eq!(spaced.accept(), Renamed::Named("api".into()));
    }
}
