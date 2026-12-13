//! The DDS header parser and mip layout.

use std::path::Path;

use crate::error::{DdsError, Result};
use crate::format::PixelFormat;

/// The fixed DDS header length.
const HEADER_SIZE: usize = 128;

/// The only valid header size field.
const HEADER_SIZE_FIELD: u32 = 124;

/// The DDS magic.
const MAGIC: [u8; 4] = *b"DDS ";

/// The only valid pixel-format block size.
const PIXEL_FORMAT_SIZE: u32 = 32;

/// The `DXT1` four-character code.
const FOURCC_DXT1: u32 = u32::from_le_bytes(*b"DXT1");

/// The `DXT3` four-character code.
const FOURCC_DXT3: u32 = u32::from_le_bytes(*b"DXT3");

/// The `DXT5` four-character code.
const FOURCC_DXT5: u32 = u32::from_le_bytes(*b"DXT5");

/// The `ATI1` four-character code.
const FOURCC_ATI1: u32 = u32::from_le_bytes(*b"ATI1");

/// The `ATI2` four-character code.
const FOURCC_ATI2: u32 = u32::from_le_bytes(*b"ATI2");

/// One stored mip level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MipLevel {
    /// Level width.
    pub width: u32,

    /// Level height.
    pub height: u32,

    /// Offset from the start of the payload.
    pub offset: usize,

    /// Stored byte length.
    pub size: usize,
}

/// A parsed DDS texture.
pub struct Dds {
    /// Texture width.
    width: u32,

    /// Texture height.
    height: u32,

    /// Texture depth, or one for a 2D texture.
    depth: u32,

    /// Number of mip levels.
    mipmap_count: u32,

    /// Pixel encoding.
    format: PixelFormat,

    /// Mip offsets and sizes.
    levels: Vec<MipLevel>,

    /// Pixel payload after the header.
    data: Vec<u8>,
}

impl Dds {
    /// Opens a texture from a file.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let bytes = std::fs::read(path).map_err(|source| DdsError::Io {
            path: path.to_path_buf(),
            source,
        })?;

        Self::from_bytes(bytes)
    }

    /// Parses a texture from its file bytes.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self> {
        let header = Header::parse(&bytes)?;
        let payload = bytes
            .get(HEADER_SIZE..)
            .ok_or(DdsError::TooShort { size: bytes.len() })?;
        let levels = mip_levels(&header)?;
        let expected = levels.iter().map(|level| level.size).sum::<usize>();

        if payload.len() < expected {
            return Err(DdsError::Truncated {
                expected,
                actual: payload.len(),
            });
        }

        Ok(Self {
            width: header.width,
            height: header.height,
            depth: header.depth,
            mipmap_count: header.mipmap_count,
            format: header.format,
            levels,
            data: payload.to_vec(),
        })
    }

    /// Returns the texture width.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Returns the texture height.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Returns the texture depth.
    #[must_use]
    pub const fn depth(&self) -> u32 {
        self.depth
    }

    /// Returns the number of mip levels.
    #[must_use]
    pub const fn mipmap_count(&self) -> u32 {
        self.mipmap_count
    }

    /// Returns the pixel encoding.
    #[must_use]
    pub const fn format(&self) -> PixelFormat {
        self.format
    }

    /// Returns the mip levels.
    #[must_use]
    pub fn levels(&self) -> &[MipLevel] {
        &self.levels
    }

    /// Returns the pixel payload.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data
    }
}

/// The parsed header fields.
struct Header {
    /// Texture width.
    width: u32,

    /// Texture height.
    height: u32,

    /// Texture depth.
    depth: u32,

    /// Number of mip levels.
    mipmap_count: u32,

    /// Pixel encoding.
    format: PixelFormat,
}

impl Header {
    /// Parses the fixed header.
    fn parse(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < HEADER_SIZE {
            return Err(DdsError::TooShort { size: bytes.len() });
        }

        if bytes.get(..4) != Some(MAGIC.as_slice()) {
            return Err(DdsError::MissingMagic);
        }

        let header_size = u32_at(bytes, 4);

        if header_size != HEADER_SIZE_FIELD {
            return Err(DdsError::InvalidHeaderSize { size: header_size });
        }

        let pixel_format_size = u32_at(bytes, 76);

        if pixel_format_size != PIXEL_FORMAT_SIZE {
            return Err(DdsError::InvalidPixelFormatSize {
                size: pixel_format_size,
            });
        }

        let width = u32_at(bytes, 16);
        let height = u32_at(bytes, 12);

        if width == 0 || height == 0 {
            return Err(DdsError::ZeroDimension);
        }

        let depth = u32_at(bytes, 24).max(1);
        let mipmap_count = u32_at(bytes, 28).max(1);
        let max_levels = 32 - width.max(height).leading_zeros();

        if mipmap_count > max_levels {
            return Err(DdsError::InvalidMipmapCount {
                count: mipmap_count,
            });
        }

        let four_cc = u32_at(bytes, 84);
        let format = match four_cc {
            FOURCC_DXT1 => PixelFormat::Dxt1,
            FOURCC_DXT3 => PixelFormat::Dxt3,
            FOURCC_DXT5 => PixelFormat::Dxt5,
            FOURCC_ATI1 => PixelFormat::Ati1,
            FOURCC_ATI2 => PixelFormat::Ati2,
            0 => {
                let bits = u32_at(bytes, 88);

                if bits == 0 || !bits.is_multiple_of(8) || bits > 64 {
                    return Err(DdsError::InvalidBitCount { bits });
                }

                PixelFormat::Uncompressed {
                    bytes_per_pixel: (bits / 8) as u8,
                }
            }
            _ => return Err(DdsError::UnsupportedFormat { four_cc }),
        };

        Ok(Self {
            width,
            height,
            depth,
            mipmap_count,
            format,
        })
    }
}

/// Computes the mip offsets and sizes.
fn mip_levels(header: &Header) -> Result<Vec<MipLevel>> {
    let mut levels = Vec::with_capacity(header.mipmap_count as usize);
    let mut width = header.width;
    let mut height = header.height;
    let mut depth = header.depth;
    let mut offset = 0usize;

    for _ in 0..header.mipmap_count {
        let size = header.format.level_size(width, height, depth);
        let size = usize::try_from(size).map_err(|_| DdsError::Truncated {
            expected: usize::MAX,
            actual: 0,
        })?;

        levels.push(MipLevel {
            width,
            height,
            offset,
            size,
        });
        offset = offset.checked_add(size).ok_or(DdsError::Truncated {
            expected: usize::MAX,
            actual: 0,
        })?;
        width = (width / 2).max(1);
        height = (height / 2).max(1);
        depth = (depth / 2).max(1);
    }

    Ok(levels)
}

/// Reads a little-endian `u32` from the header.
fn u32_at(bytes: &[u8], offset: usize) -> u32 {
    let mut value = [0u8; 4];

    if let Some(raw) = bytes.get(offset..offset + 4) {
        value.copy_from_slice(raw);
    }

    u32::from_le_bytes(value)
}
