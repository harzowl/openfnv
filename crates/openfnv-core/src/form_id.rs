//! A file-local FormID and its load-order-resolved form.

/// A file-local FormID.
///
/// The high byte indexes the plugin's own master list or its own record space.
/// It is not a load-order index until a plugin resolves it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FormId {
    /// The stored 32-bit value.
    raw: u32,
}

impl FormId {
    /// Wraps a raw value.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Self {
        Self { raw }
    }

    /// Builds a value from a plugin index and an object ID.
    #[must_use]
    pub const fn from_parts(plugin_index: u8, object_id: u32) -> Self {
        Self {
            raw: (plugin_index as u32) << 24 | (object_id & 0x00FF_FFFF),
        }
    }

    /// Returns the raw value.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.raw
    }

    /// Returns the file-local plugin index in the high byte.
    #[must_use]
    pub const fn plugin_index(self) -> u8 {
        (self.raw >> 24) as u8
    }

    /// Returns the object ID in the low 24 bits.
    #[must_use]
    pub const fn object_id(self) -> u32 {
        self.raw & 0x00FF_FFFF
    }
}

/// A FormID whose high byte is a load-order index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ResolvedFormId {
    /// The resolved value, stored with the same layout as a file-local ID.
    id: FormId,
}

impl ResolvedFormId {
    /// Builds a value from a load-order index and an object ID.
    #[must_use]
    pub const fn from_parts(plugin_index: u8, object_id: u32) -> Self {
        Self {
            id: FormId::from_parts(plugin_index, object_id),
        }
    }

    /// Returns the raw value.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.id.raw()
    }

    /// Returns the load-order index in the high byte.
    #[must_use]
    pub const fn plugin_index(self) -> u8 {
        self.id.plugin_index()
    }

    /// Returns the object ID in the low 24 bits.
    #[must_use]
    pub const fn object_id(self) -> u32 {
        self.id.object_id()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_and_unpacks_a_form_id() {
        let id = FormId::from_parts(0x12, 0x00ab_cdef);

        assert_eq!(id.raw(), 0x12ab_cdef);
        assert_eq!(id.plugin_index(), 0x12);
        assert_eq!(id.object_id(), 0x00ab_cdef);
    }

    #[test]
    fn masks_the_object_id_to_24_bits() {
        let id = FormId::from_parts(1, 0xffff_ffff);

        assert_eq!(id.raw(), 0x01ff_ffff);
        assert_eq!(id.object_id(), 0x00ff_ffff);
    }

    #[test]
    fn resolved_ids_use_the_same_layout() {
        let id = ResolvedFormId::from_parts(3, 0x0000_0800);

        assert_eq!(id.raw(), 0x0300_0800);
        assert_eq!(id.plugin_index(), 3);
        assert_eq!(id.object_id(), 0x0000_0800);
    }
}
