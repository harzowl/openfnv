//! A file-local FormID and its load-order-resolved form.

/// The high byte of a FormID.
///
/// In a file-local FormID it selects a position in the plugin's `MAST` list, or
/// the plugin itself when it equals the master count. In a resolved FormID it
/// is the owning plugin's position in the load order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PluginId {
    /// Meaning depends on whether the owning ID is file-local or resolved.
    raw: u8,
}

impl PluginId {
    /// No range check; the byte is used as given.
    #[must_use]
    pub const fn from_raw(raw: u8) -> Self {
        Self { raw }
    }

    /// Byte as stored, without resolving it to a plugin.
    #[must_use]
    pub const fn raw(self) -> u8 {
        self.raw
    }
}

/// The low 24 bits of a FormID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectId {
    /// The stored value, masked to 24 bits.
    raw: u32,
}

impl ObjectId {
    /// Keeps object IDs from carrying the plugin byte.
    const MASK: u32 = 0x00FF_FFFF;

    /// The all-zero object ID.
    pub const ZERO: Self = Self::from_raw(0);

    /// High bits above 24 are discarded, not rejected.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Self {
        Self {
            raw: raw & Self::MASK,
        }
    }

    /// Value as stored, always within `0..=0x00ff_ffff`.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.raw
    }
}

/// A file-local FormID.
///
/// The high byte is a [`PluginId`]. It is not a load-order index until a plugin
/// resolves it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FormId {
    /// The file-local plugin index.
    plugin: PluginId,

    /// Low 24 bits, unique only within one plugin.
    object: ObjectId,
}

impl FormId {
    /// Splits a stored value into its plugin and object parts.
    ///
    /// The high byte is a `MAST` position until a load order resolves it.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Self {
        Self {
            plugin: PluginId::from_raw((raw >> 24) as u8),
            object: ObjectId::from_raw(raw),
        }
    }

    /// Pairs the two parts; does not resolve the plugin byte.
    #[must_use]
    pub const fn from_parts(plugin: PluginId, object: ObjectId) -> Self {
        Self { plugin, object }
    }

    /// Packs the plugin byte above the object ID, matching the file layout.
    #[must_use]
    pub const fn raw(self) -> u32 {
        (self.plugin.raw() as u32) << 24 | self.object.raw()
    }

    /// Byte as stored; resolve it against a load order before use.
    #[must_use]
    pub const fn plugin_id(self) -> PluginId {
        self.plugin
    }

    /// Low 24 bits, interpreted within the owning plugin.
    #[must_use]
    pub const fn object_id(self) -> ObjectId {
        self.object
    }
}

/// A FormID whose high byte is a load-order index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ResolvedFormId {
    /// The resolved value, stored with the same layout as a file-local ID.
    id: FormId,
}

impl ResolvedFormId {
    /// Pairs a load-order index with an object ID.
    #[must_use]
    pub const fn from_parts(plugin: PluginId, object: ObjectId) -> Self {
        Self {
            id: FormId::from_parts(plugin, object),
        }
    }

    /// Packs the load-order byte above the object ID, matching the file layout.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.id.raw()
    }

    /// Load-order position of the owning plugin.
    #[must_use]
    pub const fn plugin_id(self) -> PluginId {
        self.id.plugin_id()
    }

    /// Low 24 bits, unique within the owning plugin.
    #[must_use]
    pub const fn object_id(self) -> ObjectId {
        self.id.object_id()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_and_recombines_a_form_id() {
        let id = FormId::from_raw(0x12ab_cdef);

        assert_eq!(id.plugin_id(), PluginId::from_raw(0x12));
        assert_eq!(id.object_id(), ObjectId::from_raw(0x00ab_cdef));
        assert_eq!(id.raw(), 0x12ab_cdef);
        assert_eq!(FormId::from_parts(id.plugin_id(), id.object_id()), id);
    }

    #[test]
    fn masks_the_object_id_to_24_bits() {
        assert_eq!(ObjectId::from_raw(0xffff_ffff).raw(), 0x00ff_ffff);

        let id = FormId::from_parts(PluginId::from_raw(1), ObjectId::from_raw(0xffff_ffff));

        assert_eq!(id.raw(), 0x01ff_ffff);
    }

    #[test]
    fn resolved_ids_use_the_same_layout() {
        let id = ResolvedFormId::from_parts(PluginId::from_raw(3), ObjectId::from_raw(0x0000_0800));

        assert_eq!(id.raw(), 0x0300_0800);
        assert_eq!(id.object_id(), ObjectId::from_raw(0x0000_0800));
    }
}
