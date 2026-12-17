//! Form references in a save: an index into the form id array or a created
//! form.

/// A three-byte save reference id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct RefId {
    /// Packed three-byte value.
    raw: u32,
}

impl RefId {
    /// Wraps a raw three-byte reference value.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Self {
        Self { raw }
    }

    /// Returns the packed three-byte value.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.raw
    }

    /// Returns whether the reference names a form created in game.
    #[must_use]
    pub const fn is_created(self) -> bool {
        self.raw & 0x80_0000 != 0
    }

    /// Resolves the reference through the save's form id array.
    #[must_use]
    pub fn form_id(self, form_ids: &[u32]) -> Option<u32> {
        if self.is_created() {
            return Some(0xFF00_0000 | (self.raw & 0x7F_FFFF));
        }

        if self.raw == 0 {
            return None;
        }

        form_ids.get(self.raw as usize - 1).copied()
    }
}

/// Assigns save reference ids in first-use order.
#[derive(Debug, Default)]
pub(crate) struct FormTable {
    /// Raw form ids indexed by reference id minus one.
    ids: Vec<u32>,
}

impl FormTable {
    /// Returns the reference id for a form, adding it when first seen.
    pub(crate) fn ref_id(&mut self, raw: u32) -> RefId {
        if let Some(index) = self.ids.iter().position(|&id| id == raw) {
            return RefId::from_raw(index as u32 + 1);
        }

        self.ids.push(raw);
        RefId::from_raw(self.ids.len() as u32)
    }

    /// Consumes the table and returns the form id array.
    pub(crate) fn into_ids(self) -> Vec<u32> {
        self.ids
    }
}
