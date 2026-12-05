//! The sizes of the interface, in logical pixels (see «Diseño: medidas» in the
//! plan). These are not steps of the spacing scale: margins and paddings are,
//! and take a [`imperifex_domain::space::Space`].

pub const TITLE_BAR_HEIGHT: f32 = 48.0;
pub const BUTTON_WIDTH: f32 = 48.0;
/// How far in from the window's sides the mouse changes its size.
pub const RESIZE_EDGE: f32 = 8.0;
pub const TAB_HEIGHT: f32 = 32.0;
pub const TAB_RADIUS: f32 = 6.0;
/// Tabs are not squeezed under this: the ones that do not fit are listed.
pub const TAB_NARROWEST: f32 = 128.0;
/// From this width on the header has room for the name of the program.
pub const NAME_FROM: f32 = 800.0;
/// A tab with a long name gets no wider.
pub const TAB_WIDEST: f32 = 220.0;
/// The button of the menu of profiles, and those of the search box.
pub const MORE_WIDTH: f32 = 24.0;
pub const ADD_ICON: f32 = 16.0;
pub const MENU_WIDTH: f32 = 220.0;
/// The search box.
pub const SEARCH_WIDTH: f32 = 360.0;
pub const SEARCH_HEIGHT: f32 = 36.0;
/// The settings screen: its widest, each row, and the room of a row's value.
pub const SETTINGS_WIDTH: f32 = 640.0;
pub const SETTING_HEIGHT: f32 = 44.0;
pub const SETTING_VALUE: f32 = 220.0;
pub const BLOCK_RADIUS: f32 = 4.0;
pub const RESULT_ICON: f32 = 14.0;
pub const EDITOR_RADIUS: f32 = 8.0;
pub const CURSOR_WIDTH: f32 = 2.0;
/// The line around a box.
pub const BORDER: f32 = 1.0;

/// The sizes of letters, those of the guide's kinds of text, and of icons.
pub const TEXT: f32 = 20.0;
pub const TITLE_TEXT: f32 = 24.0;
pub const SECONDARY_TEXT: f32 = 16.0;
pub const BUTTON_ICON: f32 = 16.0;
pub const TAB_TEXT: f32 = 20.0;

/// A logical measure in whole physical pixels at the window's `scale`.
pub fn px(logical: f32, scale: f32) -> u32 {
    // Rounded and never negative before the cast, which then cannot wrap.
    (logical * scale).round().max(0.0) as u32
}

#[cfg(test)]
mod tests {
    use imperifex_domain::type_style::TextStyle;

    use super::*;

    #[test]
    fn the_letters_of_the_parts_are_those_of_the_guides_kinds_of_text() {
        for (logical, style) in [
            (TEXT, TextStyle::Tab),
            (TAB_TEXT, TextStyle::Tab),
            (SECONDARY_TEXT, TextStyle::Meta),
            (TITLE_TEXT, TextStyle::ActiveAgent),
        ] {
            assert_eq!(px(logical, 1.0), style.px(1.0), "{style:?}");
        }
    }
}
