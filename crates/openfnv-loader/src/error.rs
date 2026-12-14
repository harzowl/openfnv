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
        /// The plugin parser or archive error that stopped the load.
        #[from]
        source: EsmError,
    },

    /// A typed record failed to decode.
    #[error(transparent)]
    Data {
        /// The typed-record decoder error.
        #[from]
        source: DataError,
    },

    /// A world operation failed.
    #[error(transparent)]
    World {
        /// The world mutation that failed.
        #[from]
        source: WorldError,
    },

    /// A cell child has no enclosing cell-children group.
    #[error("record {record:?} has no enclosing cell group")]
    MissingCellGroup {
        /// The child record found outside a cell group.
        record: FormId,
    },

    /// A record's form header is missing from the world.
    #[error("form {form:?} is not in the world")]
    MissingForm {
        /// The record whose header is missing.
        form: FormId,
    },

    /// A cell group label has no cell in the world.
    #[error("cell {cell:?} is not in the world")]
    MissingCell {
        /// The group label with no matching cell.
        cell: FormId,
    },

    /// A cell's worldspace label has no worldspace in the world.
    #[error("cell {cell:?} has no worldspace {worldspace:?}")]
    MissingWorldspace {
        /// The cell being placed in a worldspace.
        cell: FormId,

        /// The label that has no worldspace form.
        worldspace: FormId,
    },

    /// A reference's base form is not in the world.
    #[error("reference {reference:?} has no base form {base:?}")]
    MissingBase {
        /// Placed reference that failed, when the loader can identify it.
        reference: FormId,

        /// Its base form, which is missing.
        base: FormId,
    },
}

/// Every fallible load returns this.
pub type Result<T> = std::result::Result<T, LoadError>;
