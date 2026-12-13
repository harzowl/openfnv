//! Errors returned while starting or restoring a session.

use openfnv_core::FormId;

/// A session could not start or restore.
#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    /// The requested cell is not in the world.
    #[error("cell {cell:?} is not in the world")]
    MissingCell {
        /// The requested FormID.
        cell: FormId,
    },

    /// The cell has no landscape heights.
    #[error("cell {cell:?} has no landscape heights")]
    MissingLandscape {
        /// The cell FormID.
        cell: FormId,
    },

    /// The cell has no exterior grid or entry pose.
    #[error("cell {cell:?} has no entry pose")]
    MissingSpawn {
        /// The cell FormID.
        cell: FormId,
    },

    /// The character has no position.
    #[error("the character has no position")]
    MissingPose,

    /// A save belongs to another cell.
    #[error("save cell {saved:?} does not match {current:?}")]
    WrongCell {
        /// The saved cell.
        saved: FormId,

        /// The session cell.
        current: FormId,
    },

    /// The save layer failed.
    #[error(transparent)]
    Save {
        /// The save error.
        #[from]
        source: openfnv_save::SaveError,
    },
}

/// A result with the session error.
pub type Result<T> = std::result::Result<T, SessionError>;
