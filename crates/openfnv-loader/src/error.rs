//! Errors returned while loading a plugin.

use openfnv_core::FormId;
use openfnv_data::DataError;
use openfnv_formats_esm::EsmError;
use openfnv_world::WorldError;

/// A plugin could not be loaded into the world.
#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    /// The format layer failed.
    #[error(transparent)]
    Esm {
        /// The format error.
        #[from]
        source: EsmError,
    },

    /// A typed record failed to decode.
    #[error(transparent)]
    Data {
        /// The decoder error.
        #[from]
        source: DataError,
    },

    /// A world operation failed.
    #[error(transparent)]
    World {
        /// The world error.
        #[from]
        source: WorldError,
    },

    /// A reference has no enclosing cell-children group.
    #[error("reference {reference:?} has no enclosing cell group")]
    MissingCellGroup {
        /// The reference's resolved FormID.
        reference: FormId,
    },

    /// A record's form header is missing from the world.
    #[error("form {form:?} is not in the world")]
    MissingForm {
        /// The record's resolved FormID.
        form: FormId,
    },

    /// A cell group label has no cell in the world.
    #[error("cell {cell:?} is not in the world")]
    MissingCell {
        /// The cell's resolved FormID.
        cell: FormId,
    },

    /// A cell's worldspace label has no worldspace in the world.
    #[error("cell {cell:?} has no worldspace {worldspace:?}")]
    MissingWorldspace {
        /// The cell's resolved FormID.
        cell: FormId,

        /// The worldspace's resolved FormID.
        worldspace: FormId,
    },

    /// A reference's base form is not in the world.
    #[error("reference {reference:?} has no base form {base:?}")]
    MissingBase {
        /// The reference's resolved FormID.
        reference: FormId,

        /// The base form's resolved FormID.
        base: FormId,
    },
}

/// A result with the loader error.
pub type Result<T> = std::result::Result<T, LoadError>;
