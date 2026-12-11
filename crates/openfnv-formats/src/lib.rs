#![deny(unsafe_code)]

//! Parsers for the game's data files.
//!
//! This crate does not depend on the engine. Callers get plain data types and
//! typed errors, and decide what to do with them.

pub mod asset;
pub mod dds;
pub mod esm;
pub mod nif;
pub mod terrain;

use serde::{Deserialize, Serialize};

/// A 32-bit form identifier.
///
/// The high byte selects the plugin in the load order. The low 24 bits are the
/// object ID inside that plugin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FormId {
    raw: u32,
}

impl FormId {
    /// Shift that moves the plugin index into the low byte.
    const PLUGIN_INDEX_SHIFT: u32 = 24;

    /// Mask for the object ID in the low 24 bits.
    const OBJECT_ID_MASK: u32 = 0x00FF_FFFF;

    /// Wraps a raw 32-bit value.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Self {
        Self { raw }
    }

    /// Builds a FormID from a plugin index and an object ID.
    ///
    /// The plugin index fills the high byte and the object ID is masked to the
    /// low 24 bits.
    #[must_use]
    pub const fn from_parts(plugin_index: u8, object_id: u32) -> Self {
        let plugin = (plugin_index as u32) << Self::PLUGIN_INDEX_SHIFT;

        Self {
            raw: plugin | (object_id & Self::OBJECT_ID_MASK),
        }
    }

    /// Returns the raw value.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.raw
    }

    /// Returns the plugin index stored in the high byte.
    #[must_use]
    pub const fn plugin_index(self) -> u8 {
        (self.raw >> Self::PLUGIN_INDEX_SHIFT) as u8
    }

    /// Returns the object ID stored in the low 24 bits.
    #[must_use]
    pub const fn object_id(self) -> u32 {
        self.raw & Self::OBJECT_ID_MASK
    }
}

#[cfg(test)]
mod tests {
    use super::FormId;

    #[test]
    fn splits_the_high_byte() {
        let id = FormId::from_raw(0xAB12_3456);

        assert_eq!(id.plugin_index(), 0xAB);
        assert_eq!(id.object_id(), 0x12_3456);
        assert_eq!(id.raw(), 0xAB12_3456);
    }

    #[test]
    fn builds_from_parts() {
        let id = FormId::from_parts(0xAB, 0xFF12_3456);

        assert_eq!(id.raw(), 0xAB12_3456);
        assert_eq!(id.plugin_index(), 0xAB);
        assert_eq!(id.object_id(), 0x12_3456);
    }
}
