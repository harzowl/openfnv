#![deny(unsafe_code)]

//! Fallout: New Vegas `.fos` save containers.
//!
//! The codec follows the retail container layout: header, screenshot, minor
//! version, plugin list, file-location table, global data, change forms, form
//! id arrays and save history. The session restores the player place, pose and
//! clock globals; unsupported state stays outside this layer.

mod container;
mod error;
mod file;
mod header;
mod naming;
mod pipe;
mod state;
mod table;

#[cfg(test)]
mod tests;

pub use container::{ChangeForm, FosFile, GlobalData, MAGIC, MINOR_VERSION, VERSION};
pub use error::{Result, SaveError};
pub use file::{read_metadata, read_save, write_document};
pub use header::{Header, format_play_time, parse_play_time};
pub use naming::{
    SaveEntry, file_name, list_saves, next_save_number, saves_directory, scrubbed_name,
};
pub use pipe::{BAR, PipeReader, PipeWriter};
pub use state::{LoadedSave, Place, SaveDocument, SaveState, State};
pub use table::RefId;

/// The player reference FormID in the base plugin.
pub const PLAYER_FORM_ID: u32 = 0x14;

/// Screen width used for a default save screenshot.
pub const SCREENSHOT_WIDTH: u32 = 512;

/// Screen height used for a default save screenshot.
pub const SCREENSHOT_HEIGHT: u32 = 288;

/// Save type of an actor reference (`ACHR`).
pub const SAVE_TYPE_ACHR: u8 = 1;

/// Save type of the player location global data entry.
pub const GLOBAL_DATA_LOCATION: u32 = 1;

/// Save type of the changed global values entry.
pub const GLOBAL_DATA_GLOBALS: u32 = 3;

/// Save type of the empty PC temporary effects entry.
pub const GLOBAL_DATA_TEMP_EFFECTS: u32 = 1000;

/// Reference change flag carrying an initial reference location.
pub const FLAG_REFR_MOVE: u32 = 0x2;
