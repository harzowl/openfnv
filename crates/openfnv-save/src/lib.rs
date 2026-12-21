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
mod serde_records;
mod state;

#[cfg(test)]
mod tests;

pub use error::{Result, SaveError};
pub use file::write_document;
pub use header::{Header, format_play_time, parse_play_time};
pub use naming::{
    SaveEntry, backup_path, next_save_number, saves_directory, scrubbed_name, sort_saves,
};
pub use state::{
    AppearancePreset, ChangedGlobal, CharacterProgression, GlobalValue, ItemBaseValue, LoadedSave,
    Place, SaveCharacterState, SaveDocument, SaveInventoryState, SaveOpeningState, SaveScriptFlags,
    SaveScriptRecords, SaveScriptState, SaveState, SavedAppearance, SavedControls, SavedFurniture,
    SavedInventory, SavedInventoryStack, SavedItemValue, SavedLocalValue, SavedLocals,
    SavedLockState, SavedObjective, SavedQuestProgress, SavedQuestState, SavedReferenceCondition,
    SavedReferenceDoor, SavedReferenceInventory, SavedReferenceOverride, SavedReferencePlacement,
    SavedSex, SavedSpecial, State,
};
