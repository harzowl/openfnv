use crate::dds::decode::decode_level;
use crate::dds::error::DdsError;
use crate::dds::format::{DdsFormat, level_size};
use crate::dds::header::{DdsHeader, FILE_HEADER_BYTES};

/// One mip level exactly as stored in the file.
///
/// `data` holds source bytes: compressed blocks for BC layouts, or tightly
/// packed source pixels for uncompressed layouts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DdsLevel {
    /// Level width in pixels.
    pub width: u32,

    /// Level height in pixels.
    pub height: u32,

    /// Packed source bytes for this level.
    pub data: Vec<u8>,
}

/// One mip level decoded to tightly packed RGBA8.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedLevel {
    /// Level width in pixels.
    pub width: u32,

    /// Level height in pixels.
    pub height: u32,

    /// RGBA8 pixels, four bytes per pixel, in row-major order.
    pub data: Vec<u8>,
}

/// A parsed DDS texture and its complete mip chain.
///
/// The container has no colour-space flag. [`DdsImage::decode_rgba8`] returns
/// the stored values unchanged, so the caller decides whether to upload them
/// as sRGB or linear data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DdsImage {
    /// Base-level width in pixels.
    pub width: u32,

    /// Base-level height in pixels.
    pub height: u32,

    /// Source layout.
    pub format: DdsFormat,

    /// Whether the source format carries alpha by design.
    ///
    /// BC2, BC3, and uncompressed layouts with an alpha mask are `true`. BC1's
    /// optional one-bit alpha is not counted; a caller that needs it must use
    /// the material's alpha flags or inspect the decoded pixels.
    pub has_alpha: bool,

    /// Mip levels, largest first.
    pub levels: Vec<DdsLevel>,
}

impl DdsImage {
    /// Parses a DDS file from its bytes.
    ///
    /// The payload must contain exactly the levels implied by the header and
    /// dimensions. Trailing bytes are a [`DdsError::SizeMismatch`].
    pub fn parse(bytes: &[u8]) -> Result<Self, DdsError> {
        let header = DdsHeader::parse(bytes)?;
        let info = DdsFormat::from_pixel_format(&header.pixel_format)?;
        let level_count = header.level_count()?;
        let payload = bytes
            .get(FILE_HEADER_BYTES..)
            .ok_or(DdsError::TruncatedHeader {
                needed: FILE_HEADER_BYTES,
                actual: bytes.len(),
            })?;
        let levels = build_levels(
            payload,
            info.format,
            level_count,
            header.width,
            header.height,
        )?;

        Ok(Self {
            width: header.width,
            height: header.height,
            format: info.format,
            has_alpha: info.has_alpha,
            levels,
        })
    }

    /// Decodes every mip level to tightly packed RGBA8.
    ///
    /// The returned vector has one entry per level in [`DdsImage::levels`].
    /// Each entry's `data` holds `width * height * 4` bytes.
    #[must_use]
    pub fn decode_rgba8(&self) -> Vec<DecodedLevel> {
        self.levels
            .iter()
            .map(|level| DecodedLevel {
                width: level.width,
                height: level.height,
                data: decode_level(self.format, self.has_alpha, level),
            })
            .collect()
    }

    /// Returns the mean RGB across the smallest mip level, in `0..=1`.
    ///
    /// The smallest level averages the whole image, so this is a cheap
    /// estimate of a layer's macro colour.
    #[must_use]
    pub fn color_mean(&self) -> Option<[f32; 3]> {
        let decoded = self.smallest_level()?;

        Some([
            mean_channel(&decoded, 0)?,
            mean_channel(&decoded, 1)?,
            mean_channel(&decoded, 2)?,
        ])
    }

    /// Returns the mean alpha across the smallest mip level, in `0..=1`.
    ///
    /// The smallest level averages the whole image, so this is a cheap
    /// estimate of an authored mask held in the alpha channel. Formats
    /// without alpha return `None`.
    #[must_use]
    pub fn alpha_mean(&self) -> Option<f32> {
        if !self.has_alpha {
            return None;
        }

        mean_channel(&self.smallest_level()?, 3)
    }

    /// Decodes the smallest mip level to RGBA8.
    fn smallest_level(&self) -> Option<Vec<u8>> {
        let level = self.levels.last()?;

        Some(decode_level(self.format, self.has_alpha, level))
    }
}

/// Returns one channel's mean across decoded RGBA8 pixels.
fn mean_channel(decoded: &[u8], channel: usize) -> Option<f32> {
    let count = decoded.len() / 4;

    if count == 0 {
        return None;
    }

    let sum: u64 = decoded
        .chunks_exact(4)
        .map(|pixel| u64::from(pixel[channel]))
        .sum();

    Some(sum as f32 / (count as f32 * 255.0))
}

/// Slices the payload into one entry per mip level.
fn build_levels(
    payload: &[u8],
    format: DdsFormat,
    count: u32,
    width: u32,
    height: u32,
) -> Result<Vec<DdsLevel>, DdsError> {
    let mut levels = Vec::with_capacity(count as usize);
    let mut offset = 0usize;

    for index in 0..count {
        let (level_width, level_height) = level_dimensions(width, height, index);
        let size = level_size(format, level_width, level_height)?;
        let end = offset.checked_add(size).ok_or(DdsError::SizeOverflow {
            width: level_width,
            height: level_height,
        })?;
        let Some(data) = payload.get(offset..end) else {
            return Err(DdsError::TruncatedData {
                level: index as usize,
                expected: end,
                actual: payload.len(),
            });
        };

        levels.push(DdsLevel {
            width: level_width,
            height: level_height,
            data: data.to_vec(),
        });
        offset = end;
    }

    if offset != payload.len() {
        return Err(DdsError::SizeMismatch {
            expected: offset,
            actual: payload.len(),
        });
    }

    Ok(levels)
}

/// Halves the base dimensions once per level, with a floor of one.
fn level_dimensions(width: u32, height: u32, index: u32) -> (u32, u32) {
    let level_width = width.checked_shr(index).unwrap_or(0).max(1);
    let level_height = height.checked_shr(index).unwrap_or(0).max(1);

    (level_width, level_height)
}
