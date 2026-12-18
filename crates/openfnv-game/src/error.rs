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

    /// An exterior save names a cell that is not loaded in its worldspace.
    #[error("worldspace {worldspace:?} has no cell at grid ({x}, {y})")]
    MissingWorldspace {
        /// Worldspace named by the save.
        worldspace: FormId,

        /// Grid X of the missing cell.
        x: i32,

        /// Grid Y of the missing cell.
        y: i32,
    },

    /// The save layer failed.
    #[error(transparent)]
    Save {
        /// Passed through from the save layer.
        #[from]
        source: openfnv_save::SaveError,
    },

    /// Lazy cell payload loading failed.
    #[error(transparent)]
    Load {
        /// Passed through from the loader.
        #[from]
        source: openfnv_loader::LoadError,
    },

    /// The deferred cell worker could not start.
    #[error("cannot start deferred cell worker: {source}")]
    CellWorker {
        /// Operating-system thread creation failure.
        #[source]
        source: std::io::Error,
    },
}

/// Every fallible session operation returns this.
pub type Result<T> = std::result::Result<T, SessionError>;
