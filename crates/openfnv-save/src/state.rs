//! Session state stored in an OpenFNV save.

use openfnv_core::FormId;
use openfnv_data::{CellGrid, Transform};

use crate::error::Result;
use crate::header::Header;

/// Where the player was when the save was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// An interior cell with a fixed FormID.
    Interior {
        /// Cell FormID.
        cell: FormId,
    },

    /// An exterior cell addressed by worldspace and grid square.
    Exterior {
        /// Worldspace FormID.
        worldspace: FormId,

        /// Exterior cell grid coordinates.
        grid: CellGrid,
    },
}

/// Reference-space state restored from a save.
#[derive(Debug, Clone, PartialEq)]
pub struct SaveState {
    /// Cell or exterior grid containing the player.
    pub place: Place,

    /// Player feet position and reference rotation.
    pub transform: Transform,

    /// Changed global values referenced by FormID.
    pub globals: Vec<(FormId, f32)>,
}

/// Legacy name kept for callers that describe the restored state.
pub type State = SaveState;

/// Inputs for writing one OpenFNV save file.
#[derive(Debug, Clone, PartialEq)]
pub struct SaveDocument {
    /// Header shown in the save list and written to the file.
    pub header: Header,

    /// Plugin load order recorded in the save.
    pub plugins: Vec<String>,

    /// Place and player pose.
    pub state: SaveState,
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

impl SaveDocument {
    /// Serializes the document to the project-owned binary format.
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        crate::codec::encode_document(self)
    }

    /// Parses a complete project-owned save document.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        crate::codec::decode_document(bytes)
    }
}
