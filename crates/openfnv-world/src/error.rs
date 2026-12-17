//! Errors returned by world operations.

use openfnv_core::FormId;
use openfnv_data::RecordKind;

/// A world operation failed.
#[derive(Debug, thiserror::Error)]
pub enum WorldError {
    /// A form with this ID is already in the world.
    #[error("form {id:?} already exists")]
    DuplicateForm {
        /// ID already present in the form index.
        id: FormId,
    },

    /// A form handle does not belong to a live form.
    #[error("form handle is stale")]
    StaleForm,

    /// A cell handle does not belong to a live cell.
    #[error("cell handle is stale")]
    StaleCell,

    /// A reference handle does not belong to a live reference.
    #[error("reference handle is stale")]
    StaleReference,

    /// A cell with this FormID is already in the world.
    #[error("cell {id:?} already exists")]
    DuplicateCell {
        /// ID of the form that already has a cell entry.
        id: FormId,
    },

    /// The form has a different record kind than the operation needs.
    #[error("form is {actual:?}, expected {expected:?}")]
    WrongKind {
        /// The kind the operation needs.
        expected: RecordKind,

        /// Record kind stored on the form.
        ///
        /// Reported alongside `expected` when the operation rejects the form.
        actual: RecordKind,
    },

    /// The reference's base ID does not match the supplied base form.
    #[error("reference base {actual:?} does not match {expected:?}")]
    BaseMismatch {
        /// The base form's ID.
        expected: FormId,

        /// The reference data's base ID.
        actual: FormId,
    },
}

/// Result type for fallible world mutations.
pub type Result<T> = std::result::Result<T, WorldError>;
