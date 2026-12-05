//! The scale of the Arena style (guide, 5.1): every size of the interface's
//! frame is one of these, in whole rems. The cell of the grid is not: the font
//! rules it.

/// One rem, in logical pixels. Written only here.
const REM: f32 = 16.0;

/// So many rems in physical pixels at the system's `scale` (1.0 is 100 %),
/// whole so that nothing looks blurred.
fn whole(rem: f32, scale: f32) -> u32 {
    // Rounded and never negative before the cast, which then cannot wrap: a
    // nonsense scale gives 0.
    (rem * REM * scale).round().max(0.0) as u32
}

/// A closed set of sizes: each with how many rems it is.
macro_rules! sizes {
    ($(#[$doc:meta])* $name:ident { $($(#[$each:meta])* $step:ident = $rem:literal,)+ }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name {
            $($(#[$each])* $step,)+
        }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$step),+];

            pub fn rem(self) -> f32 {
                match self {
                    $(Self::$step => $rem,)+
                }
            }

            /// In physical pixels at the system's `scale`.
            pub fn px(self, scale: f32) -> u32 {
                whole(self.rem(), scale)
            }
        }
    };
}

sizes!(
    /// Paddings, margins and gaps.
    Space {
        /// Only inside one group.
        Half = 0.5,
        One = 1.0,
        /// The margin at the sides of the content.
        Two = 2.0,
        Three = 3.0,
        Four = 4.0,
    }
);

sizes!(
    /// How tall a control is.
    Height {
        /// Chips and marks.
        Chip = 2.0,
        /// Buttons, tabs and rows of one line.
        Control = 3.0,
        /// Rows of two lines.
        TwoLines = 4.0,
    }
);

sizes!(
    /// The sizes of the interface's letters.
    TypeSize {
        Body = 1.0,
        Ui = 1.25,
        Lead = 1.5,
        /// Only in the titles of panels.
        Title = 2.0,
    }
);

sizes!(
    IconSize {
        Small = 1.0,
        Medium = 1.5,
        Large = 2.0,
    }
);

/// A fixed width: a whole number of rems.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Width(u16);

impl Width {
    pub const fn rem(count: u16) -> Self {
        Self(count)
    }

    pub fn px(self, scale: f32) -> u32 {
        whole(f32::from(self.0), scale)
    }
}

/// The lines, the only sizes said in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stroke {
    /// Around what has the keyboard.
    Focus,
    /// Of the icons.
    Icon,
    /// Between split panes.
    Split,
}

impl Stroke {
    /// In physical pixels at the system's `scale`: never thinner than one.
    pub fn px(self, scale: f32) -> u32 {
        let logical = match self {
            Self::Focus | Self::Icon | Self::Split => 2.0,
        };
        ((logical * scale).round().max(1.0)) as u32
    }
}

/// How far inside a control the line that shows the focus goes, in logical
/// pixels.
const FOCUS_INSET: f32 = 6.0;

/// [`FOCUS_INSET`] in physical pixels.
pub fn focus_inset(scale: f32) -> u32 {
    (FOCUS_INSET * scale).round().max(0.0) as u32
}

#[cfg(test)]
mod tests;
