//! Form headers owned by the world.

use openfnv_core::{FormId, Handle};
use openfnv_data::RecordKind;

/// A handle to one form header.
pub type FormHandle = Handle<Form>;

/// The header shared by every form in the world.
pub struct Form {
    /// The form's resolved FormID.
    id: FormId,

    /// Selects which component table accepts the form.
    kind: RecordKind,

    /// Raw record flags, kept as stored in the file.
    flags: u32,
}

impl Form {
    /// Only the world creates headers, so its ID index stays consistent.
    pub(crate) const fn new(id: FormId, kind: RecordKind, flags: u32) -> Self {
        Self { id, kind, flags }
    }

    /// Key used in the world's form index.
    #[must_use]
    pub const fn id(&self) -> FormId {
        self.id
    }

    /// Checked before a component or reference is attached.
    #[must_use]
    pub const fn kind(&self) -> RecordKind {
        self.kind
    }

    /// For a reference, bit `0x800` marks it as initially disabled.
    #[must_use]
    pub const fn flags(&self) -> u32 {
        self.flags
    }
}
