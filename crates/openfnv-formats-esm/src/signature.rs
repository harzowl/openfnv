//! Record and subrecord signatures, and record flags.

use std::fmt;

/// A four-character record or subrecord signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Signature {
    /// Raw signature bytes in file order.
    raw: [u8; 4],
}

impl Signature {
    /// The plugin header record.
    pub const TES4: Self = Self::new(*b"TES4");

    /// A group header.
    pub const GRUP: Self = Self::new(*b"GRUP");

    /// A subrecord carrying the extended size of the next subrecord.
    pub const XXXX: Self = Self::new(*b"XXXX");

    /// The plugin header data.
    pub const HEDR: Self = Self::new(*b"HEDR");

    /// One master filename.
    pub const MAST: Self = Self::new(*b"MAST");

    /// Size data for the preceding master.
    pub const DATA: Self = Self::new(*b"DATA");

    /// Plugin author.
    pub const CNAM: Self = Self::new(*b"CNAM");

    /// Plugin description.
    pub const SNAM: Self = Self::new(*b"SNAM");

    /// Creates a signature from four bytes.
    #[must_use]
    pub const fn new(raw: [u8; 4]) -> Self {
        Self { raw }
    }

    /// Returns the raw bytes.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 4] {
        &self.raw
    }
}

impl fmt::Display for Signature {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&String::from_utf8_lossy(&self.raw))
    }
}

/// Raw record flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RecordFlags {
    /// The stored 32-bit value.
    raw: u32,
}

impl RecordFlags {
    /// Master-file flag, meaningful on the `TES4` header record.
    const MASTER: u32 = 0x0000_0001;

    /// Localized-plugin flag.
    const LOCALIZED: u32 = 0x0000_0080;

    /// Deleted-record flag.
    const DELETED: u32 = 0x0000_0020;

    /// Compressed-record flag.
    const COMPRESSED: u32 = 0x0004_0000;

    /// Wraps a raw flag value.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Self {
        Self { raw }
    }

    /// Returns the raw value.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.raw
    }

    /// Returns whether the master flag is set.
    #[must_use]
    pub const fn is_master(self) -> bool {
        self.raw & Self::MASTER != 0
    }

    /// Returns whether the localized flag is set.
    #[must_use]
    pub const fn is_localized(self) -> bool {
        self.raw & Self::LOCALIZED != 0
    }

    /// Returns whether the record data is compressed.
    #[must_use]
    pub const fn is_compressed(self) -> bool {
        self.raw & Self::COMPRESSED != 0
    }

    /// Returns whether the record is marked deleted.
    #[must_use]
    pub const fn is_deleted(self) -> bool {
        self.raw & Self::DELETED != 0
    }
}
