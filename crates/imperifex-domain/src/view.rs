//! What crosses between the window and the interface: what there is to show,
//! where the mouse is and what the user asked for.

use crate::i18n::Language;
use crate::theme::Palette;

/// Everything the interface needs to draw the window.
#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    pub title: String,
    /// The profile of the shell of each tab, told when the mouse rests on it.
    pub tab_profiles: Vec<String>,
    /// What each tab is called, from the left.
    pub tabs: Vec<String>,
    /// Which of them is seen.
    pub active_tab: usize,
    /// The field where a tab's name is written, while it is open.
    pub renaming: Option<RenamingView>,
    /// The menu of the header, while one is open.
    pub menu: Option<MenuView>,
    pub focus: Focus,
    /// The settings screen, while it is open: it takes the output's place.
    pub settings: Option<SettingsView>,
    /// The search box, while it is open.
    pub search: Option<SearchView>,
    /// The mouse is on a link that a click would open.
    pub on_link: bool,
    pub language: Language,
    pub palette: &'static Palette,
    /// The system's scale: 1.0 is 100 %.
    pub scale: f32,
    /// Width and height in physical pixels.
    pub window: (u32, u32),
    pub maximized: bool,
    pub focused: bool,
    /// A program uses the whole screen: the output gets no margins (T-D5).
    pub full_screen: bool,
    /// The system asks for no animations.
    pub reduced_motion: bool,
    /// The system's high contrast is on, and `palette` has its colours.
    pub high_contrast: bool,
    /// What went wrong, one line each, shown where the output goes.
    pub notice: Vec<String>,
    /// The command editor, while a command is to be written in it.
    pub editor: Option<EditorView>,
    /// The short notice that is seen now.
    pub toast: Option<String>,
    /// The blocks with rows in view, from the top down.
    pub blocks: Vec<BlockView>,
}

/// A menu that hangs from the header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuView {
    /// The names of the profiles a new tab can open.
    Profiles(Vec<String>),
    /// The tabs that do not fit.
    HiddenTabs,
}

/// What has the keyboard: the terminal, or a control of the header, gone to
/// with `F6` (P13).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Focus {
    #[default]
    Terminal,
    /// The tab seen.
    Tab,
    AddTab,
    Minimize,
    Maximize,
    Close,
}

/// The settings screen as it is to be drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsView {
    pub rows: Vec<SettingRow>,
    /// The row the keys change.
    pub chosen: usize,
    /// Why the last change was not saved.
    pub warning: Option<String>,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingRow {
    pub label: String,
    pub value: String,
}

/// The search box as it is to be drawn.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchView {
    pub query: String,
    /// Which match is seen, from 1, and how many there are; `None` with none.
    pub found: Option<(usize, usize)>,
}

/// A block of the output as it is to be drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockView {
    pub id: u32,
    /// Its rows in view, in physical pixels.
    pub top: i32,
    pub height: u32,
    /// A line goes at its top: it starts in view, after something else.
    pub divided: bool,
    /// The top of the row that says of it, where there is room for one.
    pub head: Option<i32>,
    /// The row of its command, if it is in view.
    pub command: Option<CommandRow>,
    pub ran: Option<RanView>,
    pub facts: BlockFacts,
    pub selected: bool,
}

/// What is said of a block over its command.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BlockFacts {
    /// As it is shown.
    pub folder: Option<String>,
    pub branch: Option<String>,
    /// The time it started at, as it is shown.
    pub at: Option<String>,
    /// How long it has been running, while it runs.
    pub running: Option<String>,
    /// Its command is known, so that it can be run again.
    pub repeatable: bool,
}

/// The row of a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandRow {
    pub y: i32,
    pub height: u32,
    /// How much of it is empty at its right, in physical pixels.
    pub free: u32,
}

/// How a command ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RanView {
    /// 0 when it went well.
    pub code: i32,
    /// How long it ran, as it is said.
    pub took: Option<String>,
}

/// The command editor as it is to be drawn.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EditorView {
    /// The shell's prompt, one line per row.
    pub prompt: Vec<String>,
    pub lines: Vec<String>,
    /// The line of the cursor and how many characters are before it.
    pub cursor: (usize, usize),
    /// What follows the text, in grey.
    pub suggestion: String,
    /// The command has several lines and this shell cannot take them.
    pub refused: bool,
    /// The size of the letters of the prompt and the command, in physical
    /// pixels: that of the output.
    pub letters: u32,
    /// How many files of the folder's repository have changes, if any do.
    pub changes: Option<u32>,
    /// The shell's folder, as it is shown, and its branch.
    pub folder: Option<String>,
    pub branch: Option<String>,
    /// What `Tab` would write for the word at the cursor.
    pub completion: Option<String>,
}

/// A place in physical pixels from the top left of the window.
pub type Point = (i32, i32);

/// What the mouse is doing, as the window saw it since the last frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Pointer {
    /// `None` when it is outside the window.
    pub position: Option<Point>,
    /// Where the left button went down, while it is down and on its release.
    pub held_from: Option<Point>,
    pub pressed: bool,
    pub released: bool,
    pub double_click: bool,
    pub right_click: bool,
    /// Another button than the left one, and whether it went down or up.
    pub other: Option<(Button, bool)>,
    /// The press is the third of three in a row.
    pub triple_click: bool,
    /// The keys held.
    pub keys: Keys,
    /// It has been still long enough to be told what is under it.
    pub rested: bool,
}

/// A button of the mouse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Left,
    Middle,
    Right,
}

/// The keys that change what the mouse does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Keys {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
}

/// A side or a corner of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    North,
    South,
    East,
    West,
    NorthEast,
    NorthWest,
    SouthEast,
    SouthWest,
}

/// What the field of a tab's name shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenamingView {
    /// The tab's place, from the left.
    pub tab: usize,
    pub text: String,
    /// All of it is selected: what is written takes its place.
    pub selected: bool,
}

/// What the user asked of the program through the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Minimize,
    ToggleMaximize,
    Close,
    /// Move the window with the mouse.
    Drag,
    /// Change its size from that edge.
    Resize(Edge),
    /// The menu of the window that Windows draws.
    SystemMenu,
    /// Put the editor's cursor on a line of its text, after so many
    /// characters.
    PlaceCursor {
        line: usize,
        column: usize,
    },
    /// What the mouse does where nothing else of the interface is: on the
    /// output it selects, chooses a block or reaches the program.
    Output(Pointer),
    /// Copy what the command of a block wrote.
    CopyBlock(u32),
    /// Run the command of a block again.
    RepeatBlock(u32),
    /// Go to the tab at this place.
    SelectTab(usize),
    /// Write the name of the tab at this place.
    RenameTab(usize),
    CloseTab(usize),
    /// Open a tab: with the profile at this place of the menu, or the usual
    /// one.
    NewTab(Option<usize>),
    /// Open the menu of profiles, or close it.
    ToggleMenu,
    /// Open the list of the tabs that do not fit, or close it.
    ToggleHiddenTabs,
    /// Go to an older match of the search, or a newer one; close its box, or
    /// only press on it.
    SearchOlder,
    SearchNewer,
    CloseSearch,
    SearchBox,
    OpenSettings,
    CloseSettings,
    /// Change the setting of a row: to its next choice, or the one before.
    ChangeSetting {
        row: usize,
        forward: bool,
    },
}

/// The shape the mouse takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorIcon {
    #[default]
    Default,
    /// On something a click opens.
    Hand,
    Resize(Edge),
}
