//! Form headers owned by the world.

use openfnv_core::{FormId, Handle};
use openfnv_data::RecordKind;

/// A handle to one form header.
pub type FormHandle = Handle<Form>;

/// The header shared by every form in the world.
pub struct Form {
    /// The form's resolved FormID.
    id: FormId,

    /// The record kind.
    kind: RecordKind,

    /// Raw record flags.
    flags: u32,
}

impl Form {
    /// Builds a form header.
    pub(crate) const fn new(id: FormId, kind: RecordKind, flags: u32) -> Self {
        Self { id, kind, flags }
    }

    /// Returns the resolved FormID.
    #[must_use]
    pub const fn id(&self) -> FormId {
        self.id
    }

    /// Returns the record kind.
    #[must_use]
    pub const fn kind(&self) -> RecordKind {
        self.kind
    }

    /// Returns the raw record flags.
    #[must_use]
    pub const fn flags(&self) -> u32 {
        self.flags
    }
}
