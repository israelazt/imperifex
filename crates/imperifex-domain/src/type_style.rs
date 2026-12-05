//! The kinds of text of the Arena style (guide, 5.2): each says its font, its
//! size and its weight.

use crate::draw::{UiFont, Weight};
use crate::scale::TypeSize;

/// A row of the guide's table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextStyle {
    PanelTitle,
    ActiveAgent,
    AppName,
    Tab,
    TabActive,
    AgentName,
    /// The data of a block, labels and helps.
    Meta,
    SectionLabel,
    Chip,
    Command,
    Output,
    Editor,
    AgentMessage,
    Button,
    Toast,
}

impl TextStyle {
    pub const ALL: [Self; 15] = [
        Self::PanelTitle,
        Self::ActiveAgent,
        Self::AppName,
        Self::Tab,
        Self::TabActive,
        Self::AgentName,
        Self::Meta,
        Self::SectionLabel,
        Self::Chip,
        Self::Command,
        Self::Output,
        Self::Editor,
        Self::AgentMessage,
        Self::Button,
        Self::Toast,
    ];

    pub fn font(self) -> UiFont {
        use Weight::{Bold, ExtraBold, SemiBold};
        match self {
            Self::PanelTitle | Self::AppName | Self::TabActive | Self::Chip | Self::Toast => {
                UiFont::Ui(ExtraBold)
            }
            Self::ActiveAgent | Self::AgentName | Self::SectionLabel => UiFont::Ui(Bold),
            Self::Tab | Self::Meta | Self::Button => UiFont::Ui(SemiBold),
            Self::Command | Self::Editor => UiFont::Mono { bold: true },
            Self::Output | Self::AgentMessage => UiFont::MONO,
        }
    }

    /// That of the interface. The grid's texts are as big as its letters, which
    /// the user chooses: this is only their size by default.
    pub fn size(self) -> TypeSize {
        match self {
            Self::PanelTitle => TypeSize::Title,
            Self::ActiveAgent => TypeSize::Lead,
            Self::AppName
            | Self::Tab
            | Self::TabActive
            | Self::AgentName
            | Self::Button
            | Self::Toast => TypeSize::Ui,
            Self::Meta
            | Self::SectionLabel
            | Self::Chip
            | Self::Command
            | Self::Output
            | Self::Editor
            | Self::AgentMessage => TypeSize::Body,
        }
    }

    /// Whether it is written in capitals: the texts come so from the strings.
    pub fn capitals(self) -> bool {
        matches!(self, Self::PanelTitle | Self::AppName | Self::SectionLabel)
    }

    /// The size of its letters in physical pixels at the system's `scale`.
    pub fn px(self, scale: f32) -> u32 {
        self.size().px(scale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_of_text_is_a_row_of_the_guides_table() {
        let sizes = TextStyle::ALL.map(|style| style.px(1.0));
        assert_eq!(
            sizes,
            [32, 24, 20, 20, 20, 20, 16, 16, 16, 16, 16, 16, 16, 20, 20]
        );
        assert_eq!(TextStyle::Tab.font(), UiFont::Ui(Weight::SemiBold));
        assert_eq!(TextStyle::TabActive.font(), UiFont::Ui(Weight::ExtraBold));
        assert_eq!(TextStyle::Command.font(), UiFont::Mono { bold: true });
        assert!(TextStyle::AppName.capitals() && !TextStyle::Tab.capitals());
        // No text of the interface is smaller than one rem.
        assert!(TextStyle::ALL.iter().all(|style| style.size().rem() >= 1.0));
    }
}
