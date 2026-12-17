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

    /// Keeps the bytes in file order; comparison is byte-exact and
    /// case-sensitive.
    #[must_use]
    pub const fn new(raw: [u8; 4]) -> Self {
        Self { raw }
    }

    /// Byte view for matching against on-disk headers.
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

/// Raw 32-bit record flags word from a record header.
///
/// Unknown bits are retained so re-encoding a header does not silently drop
/// flags this reader does not interpret.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RecordFlags {
    /// The stored 32-bit value, including bits this reader does not interpret.
    raw: u32,
}

impl RecordFlags {
    /// Master-file flag, meaningful on the `TES4` header record.
    const MASTER: u32 = 0x0000_0001;

    /// Localized-plugin flag.
    const LOCALIZED: u32 = 0x0000_0080;

    /// Deleted-record flag.
    const DELETED: u32 = 0x0000_0020;

    /// Initially-disabled flag on a reference record.
    const INITIALLY_DISABLED: u32 = 0x0000_0800;

    /// Compressed-record flag.
    const COMPRESSED: u32 = 0x0004_0000;

    /// Keeps unknown bits so flags this reader ignores survive a round trip.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Self {
        Self { raw }
    }

    /// Returns the bits including those the reader does not interpret.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.raw
    }

    /// Tests `0x0000_0001`; only meaningful on the `TES4` header.
    #[must_use]
    pub const fn is_master(self) -> bool {
        self.raw & Self::MASTER != 0
    }

    /// Tests `0x0000_0080`; localized plugins are rejected by this reader.
    #[must_use]
    pub const fn is_localized(self) -> bool {
        self.raw & Self::LOCALIZED != 0
    }

    /// Tests `0x0004_0000`; the record body then starts with a size word and a
    /// zlib stream.
    #[must_use]
    pub const fn is_compressed(self) -> bool {
        self.raw & Self::COMPRESSED != 0
    }

    /// Tests `0x0000_0020`; exposed so the world layer can skip removed
    /// references.
    #[must_use]
    pub const fn is_deleted(self) -> bool {
        self.raw & Self::DELETED != 0
    }

    /// Tests `0x0000_0800`; on a reference this marks it disabled when its
    /// cell loads, unless an enable-state parent overrides it.
    #[must_use]
    pub const fn is_initially_disabled(self) -> bool {
        self.raw & Self::INITIALLY_DISABLED != 0
    }
}
