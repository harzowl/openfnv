//! Errors returned while starting or restoring a session.

use openfnv_core::FormId;

/// A session could not start or restore.
#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    /// The requested cell is not in the world.
    #[error("cell {cell:?} is not in the world")]
    MissingCell {
        /// The FormID the session was asked to open.
        cell: FormId,
    },

    /// The cell has no landscape heights.
    #[error("cell {cell:?} has no landscape heights")]
    MissingLandscape {
        /// The cell whose landscape is missing or empty.
        cell: FormId,
    },

    /// The cell has no exterior grid or entry pose.
    #[error("cell {cell:?} has no entry pose")]
    MissingSpawn {
        /// The cell with no grid position or entry marker.
        cell: FormId,
    },

    /// The character has no position.
    #[error("the character has no position")]
    MissingPose,

    /// A save belongs to another cell.
    #[error("save cell {saved:?} does not match {current:?}")]
    WrongCell {
        /// The cell stored in the save.
        saved: FormId,

        /// The cell the session currently occupies.
        current: FormId,
    },

    /// The save layer failed.
    #[error(transparent)]
    Save {
        /// Passed through from the save layer.
        #[from]
        source: openfnv_save::SaveError,
    },
}

/// Every fallible session operation returns this.
pub type Result<T> = std::result::Result<T, SessionError>;
