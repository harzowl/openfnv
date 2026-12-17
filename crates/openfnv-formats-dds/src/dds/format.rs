//! Supported DDS pixel formats and their mip sizes.

/// The pixel encoding stored in the payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    /// BC1, eight bytes per 4x4 block.
    Dxt1,

    /// BC2, sixteen bytes per 4x4 block.
    Dxt3,

    /// BC3, sixteen bytes per 4x4 block.
    Dxt5,

    /// BC4, eight bytes per 4x4 block.
    Ati1,

    /// BC5, sixteen bytes per 4x4 block.
    Ati2,

    /// Uncompressed true colour; the bit count gives the pixel stride.
    Uncompressed {
        /// Stride used when decoding one pixel.
        bytes_per_pixel: u8,
    },
}

impl PixelFormat {
    /// Bytes per 4x4 block, or `None` when pixels are stored individually.
    pub(crate) const fn block_size(self) -> Option<usize> {
        match self {
            Self::Dxt1 | Self::Ati1 => Some(8),
            Self::Dxt3 | Self::Dxt5 | Self::Ati2 => Some(16),
            Self::Uncompressed { .. } => None,
        }
    }

    /// Computes one level's stored bytes with checked `u64` arithmetic, or
    /// `None` when the dimensions overflow.
    ///
    /// Compressed formats round width and height up to whole 4x4 blocks before
    /// multiplying by the block size and depth; uncompressed formats multiply
    /// width, height, depth and the pixel stride. `None` lets the caller report
    /// an oversized header as truncated before any allocation.
    pub(crate) fn level_size(self, width: u32, height: u32, depth: u32) -> Option<u64> {
        let pixels = u64::from(width)
            .checked_mul(u64::from(height))?
            .checked_mul(u64::from(depth))?;

        match self {
            Self::Uncompressed { bytes_per_pixel } => {
                pixels.checked_mul(u64::from(bytes_per_pixel))
            }
            _ => {
                let blocks_x = u64::from(width).div_ceil(4);
                let blocks_y = u64::from(height).div_ceil(4);
                let block_size = u64::try_from(self.block_size()?).ok()?;

                blocks_x
                    .checked_mul(blocks_y)?
                    .checked_mul(block_size)?
                    .checked_mul(u64::from(depth))
            }
        }
    }
}
