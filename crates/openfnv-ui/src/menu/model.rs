//! Start menu modes, pages and selectable actions.

/// Whether the shared menu is showing the title menu or the pause menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MenuMode {
    /// In-game Escape pause menu.
    #[default]
    Pause,

    /// Launch main menu before any session exists.
    Title,
}

/// A start menu page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// Launch title menu's main options.
    Title,

    /// New Game confirmation prompt.
    ConfirmNewGame,

    /// Pause menu's main options.
    Main,

    /// Save list with the new-save row.
    Save,

    /// Load list, newest first.
    Load,

    /// Settings category list.
    Settings,

    /// One settings page by its `InGameSettings` index.
    Section {
        /// Index into the generated linked page list.
        index: usize,
    },

    /// Help text and controls.
    Help,

    /// Quit confirmation.
    Quit,
}

/// One selectable action on the current menu page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Open the New Game confirmation prompt from the title menu.
    TitleNewGame,

    /// Confirm starting a new game from the title menu.
    ConfirmNewGame,

    /// Cancel the New Game confirmation and return to the title menu.
    CancelNewGame,

    /// Resume gameplay.
    Continue,

    /// Open the save list.
    SavePage,

    /// Open the load list.
    LoadPage,

    /// Open the settings category list.
    SettingsPage,

    /// Open the help page.
    HelpPage,

    /// Open the quit confirmation.
    QuitPage,

    /// Return to the previous page or close the pause menu.
    Back,

    /// Move to the previous page of the active save or load list.
    PreviousPage,

    /// Move to the next page of the active save or load list.
    NextPage,

    /// Open one settings page.
    OpenSettings {
        /// Index into the generated linked page list.
        index: usize,
    },

    /// Write a new numbered save.
    NewSave,

    /// Overwrite an existing save entry.
    OverwriteSave {
        /// Index into the current save list.
        index: usize,
    },

    /// Load the selected save entry.
    LoadSave {
        /// Index into the current save list.
        index: usize,
    },

    /// Exit the game process.
    ExitGame,
}
