//! Form headers owned by the world.

use openfnv_core::{FormId, Handle};
use openfnv_data::RecordKind;

/// A handle to one form header.
pub type FormHandle = Handle<Form>;

/// One form handle wrapped for composition into world view records.
#[derive(Clone, Copy)]
pub struct FormLink {
    /// Handle identifying the form in the world arena.
    pub handle: FormHandle,
}

impl FormLink {
    /// Wraps one form handle.
    #[must_use]
    pub const fn new(handle: FormHandle) -> Self {
        Self { handle }
    }
}

/// Record kind and raw flags stored in one form header.
pub struct FormMetadata {
    /// Selects which component table accepts the form.
    kind: RecordKind,

    /// Raw record flags, kept as stored in the file.
    flags: u32,
}

/// The header shared by every form in the world.
pub struct Form {
    /// The form's resolved FormID.
    id: FormId,

    /// Record kind and raw flags decoded from the form header.
    metadata: FormMetadata,
}

impl Form {
    /// Only the world creates headers, so its ID index stays consistent.
    pub(crate) const fn new(id: FormId, kind: RecordKind, flags: u32) -> Self {
        Self {
            id,
            metadata: FormMetadata { kind, flags },
        }
    }

    /// Key used in the world's form index.
    #[must_use]
    pub const fn id(&self) -> FormId {
        self.id
    }

    /// Checked before a component or reference is attached.
    #[must_use]
    pub const fn kind(&self) -> RecordKind {
        self.metadata.kind
    }

    /// For a reference, bit `0x800` marks it as initially disabled.
    #[must_use]
    pub const fn flags(&self) -> u32 {
        self.metadata.flags
    }
}
