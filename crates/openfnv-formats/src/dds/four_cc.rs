use std::fmt;

/// Four-byte pixel-format code stored in the DDS pixel-format block.
///
/// DDS stores the code as a 32-bit word, so the byte order follows the header.
/// [`FourCc::from_raw`] always recovers the textual code from the numeric
/// value, which keeps byte-swapped headers readable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FourCc {
    /// The four code bytes in file order.
    bytes: [u8; 4],
}

impl FourCc {
    /// DXT1, equivalent to BC1.
    pub const DXT1: Self = Self::new(*b"DXT1");

    /// DXT2, a premultiplied-alpha variant this reader rejects.
    pub const DXT2: Self = Self::new(*b"DXT2");

    /// DXT3, equivalent to BC2.
    pub const DXT3: Self = Self::new(*b"DXT3");

    /// DXT4, a premultiplied-alpha variant this reader rejects.
    pub const DXT4: Self = Self::new(*b"DXT4");

    /// DXT5, equivalent to BC3.
    pub const DXT5: Self = Self::new(*b"DXT5");

    /// DX10, the extended-header variant this reader rejects.
    pub const DX10: Self = Self::new(*b"DX10");

    /// Builds a code from its four bytes.
    const fn new(bytes: [u8; 4]) -> Self {
        Self { bytes }
    }

    /// Recovers the textual code from the numeric pixel-format field.
    pub(crate) const fn from_raw(raw: u32) -> Self {
        Self {
            bytes: raw.to_le_bytes(),
        }
    }

    /// Returns the four code bytes.
    #[must_use]
    pub const fn bytes(self) -> [u8; 4] {
        self.bytes
    }
}

impl fmt::Display for FourCc {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&String::from_utf8_lossy(&self.bytes))
    }
}
