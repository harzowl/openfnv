#![deny(unsafe_code)]

//! OpenFNV's own versioned save format.
//!
//! Saves are a compact binary file owned by this project. They are not
//! compatible with retail Fallout: New Vegas `.fos` saves. A document stores
//! the save header, place, player feet pose, changed globals and plugin list.

mod codec;
mod error;
mod file;
mod header;
mod legacy;
mod naming;
mod serde_fields;
mod state;

#[cfg(test)]
mod tests;

pub use error::{Result, SaveError};
pub use file::{read_metadata, read_save, write_document};
pub use header::{Header, format_play_time, parse_play_time};
pub use naming::{
    SaveEntry, backup_path, file_name, list_saves, next_save_number, saves_directory,
    scrubbed_name, sort_saves,
};
pub use state::{
    ChangedGlobal, LoadedSave, Place, SaveCharacterState, SaveDocument, SaveInventoryState,
    SaveOpeningState, SaveScriptState, SaveState, SaveWeatherState, SavedActorAi, SavedAppearance,
    SavedControls, SavedFurniture, SavedInventory, SavedInventoryStack, SavedItemValue,
    SavedLocalValue, SavedLocals, SavedLockState, SavedObjective, SavedQuestState,
    SavedReferenceInventory, SavedReferenceOverride, SavedSex, SavedSpecial, State,
};
