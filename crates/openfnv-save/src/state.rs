//! Session state stored in an OpenFNV save.

use openfnv_core::FormId;
use openfnv_data::{CellGrid, Transform};
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::header::Header;

/// Where the player was when the save was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Place {
    /// An interior cell with a fixed FormID.
    Interior {
        /// Cell FormID.
        #[serde(with = "crate::serde_fields::form_id")]
        cell: FormId,
    },

    /// An exterior cell addressed by worldspace and grid square.
    Exterior {
        /// Worldspace FormID.
        #[serde(with = "crate::serde_fields::form_id")]
        worldspace: FormId,

        /// Exterior cell grid coordinates.
        #[serde(with = "crate::serde_fields::cell_grid")]
        grid: CellGrid,
    },
}

/// One changed global value stored in a save.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ChangedGlobal {
    /// Global FormID.
    #[serde(with = "crate::serde_fields::form_id")]
    pub form: FormId,

    /// Saved numeric value.
    pub value: f32,
}

/// Reference-space state restored from a save.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveState {
    /// Cell or exterior grid containing the player.
    pub place: Place,

    /// Player feet position and reference rotation.
    #[serde(with = "crate::serde_fields::transform")]
    pub transform: Transform,

    /// Changed global values referenced by FormID.
    pub globals: Vec<ChangedGlobal>,
}

/// Legacy name kept for callers that describe the restored state.
pub type State = SaveState;

/// Inputs for writing one OpenFNV save file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveDocument {
    /// Header shown in the save list and written to the file.
    pub header: Header,

    /// Plugin load order recorded in the save.
    pub plugins: Vec<String>,

    /// Place and player pose.
    pub state: SaveState,
}

impl SaveDocument {
    /// Returns the current OpenFNV save wire version.
    #[must_use]
    pub const fn format_version() -> u32 {
        crate::codec::VERSION
    }

    /// Returns the OpenFNV save filename extension.
    #[must_use]
    pub const fn file_extension() -> &'static str {
        crate::naming::EXTENSION
    }

    /// Serializes the document to the OpenFNV MessagePack format.
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        crate::codec::encode_document(self)
    }

    /// Parses a complete OpenFNV save document.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        crate::codec::decode_document(bytes)
    }
}

/// One complete save parsed back into domain state.
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedSave {
    /// Save header metadata.
    pub header: Header,

    /// Restored state.
    pub state: SaveState,

    /// Plugin names recorded by the save.
    pub plugins: Vec<String>,
}
