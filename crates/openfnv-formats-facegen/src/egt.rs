//! Parser and texture generator for FaceGen `FREGT003` texture-morph files.

use crate::cursor::{Cursor, invalid, read_count, read_magic, read_scale};
use crate::error::Result;

/// Magic bytes at the start of a FaceGen texture-morph file.
const MAGIC: &[u8; 8] = b"FREGT003";

/// Fixed header size before mode records.
const HEADER_BYTES: usize = 64;

/// Bytes in the fixed header before mode records after the magic.
const HEADER_FIELDS_BYTES: usize = HEADER_BYTES - 8;

/// Largest accepted texture width or height.
const MAX_DIMENSION: u32 = 4096;

/// Largest accepted mode count in one texture-morph file.
const MAX_MODES: usize = 4096;

/// Retail coordinate-basis limit used when applying texture modes.
const TEXTURE_MODE_LIMIT: usize = 30;

/// One texture mode with a scale and three signed plane channels.
#[derive(Debug, Clone, PartialEq)]
pub struct EgtMode {
    /// Mode scale from the file header.
    scale: f32,

    /// Row stride including eight-byte row padding.
    stride: usize,

    /// Signed RGB delta planes in stored bottom-up order.
    channels: [Vec<i8>; 3],
}

impl EgtMode {
    /// Returns the stored multiplier applied to signed pixel deltas before weighting.
    #[must_use]
    pub const fn scale(&self) -> f32 {
        self.scale
    }

    /// Returns one signed channel sample at a texture coordinate.
    #[must_use]
    pub fn sample(&self, channel: usize, x: usize, y: usize) -> Option<i8> {
        let plane = self.channels.get(channel)?;
        let stride = self.stride;

        plane.get(y * stride + x).copied()
    }
}

/// Generated signed modulation texture from an EGT basis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EgtTexture {
    /// Texture width in pixels.
    width: u32,

    /// Texture height in pixels.
    height: u32,

    /// Interleaved RGB channels, each value already mapped to `0..=255`.
    rgb: Vec<u8>,
}

impl EgtTexture {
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

    /// Returns the interleaved RGB bytes.
    #[must_use]
    pub fn rgb(&self) -> &[u8] {
        &self.rgb
    }

    /// Returns the modulation value for one channel at a pixel.
    #[must_use]
    pub fn sample(&self, x: usize, y: usize, channel: usize) -> Option<u8> {
        let index = (y * self.width as usize + x).checked_mul(3)? + channel;

        self.rgb.get(index).copied()
    }

    /// Samples all three channels with bilinear filtering and repeat wrapping.
    ///
    /// `u` and `v` are normalised texture coordinates with the origin at the
    /// top-left texel centre convention used by the generated image.
    #[must_use]
    pub fn sample_at(&self, u: f32, v: f32) -> [u8; 3] {
        if !u.is_finite() || !v.is_finite() || self.width == 0 || self.height == 0 {
            return [127; 3];
        }

        let width = self.width as usize;
        let height = self.height as usize;
        let x = u * self.width as f32 - 0.5;
        let y = v * self.height as f32 - 0.5;
        let x0 = x.floor() as i64;
        let y0 = y.floor() as i64;
        let tx = x - x.floor();
        let ty = y - y.floor();

        let wrap_x = |value: i64| value.rem_euclid(width as i64) as usize;
        let wrap_y = |value: i64| value.rem_euclid(height as i64) as usize;
        let left = wrap_x(x0);
        let right = wrap_x(x0 + 1);
        let top = wrap_y(y0);
        let bottom = wrap_y(y0 + 1);
        let sample = |x: usize, y: usize, channel: usize| -> f32 {
            f32::from(self.rgb[(y * width + x) * 3 + channel])
        };
        let mut result = [0u8; 3];

        for (channel, value) in result.iter_mut().enumerate() {
            let upper = sample(left, top, channel) * (1.0 - tx) + sample(right, top, channel) * tx;
            let lower =
                sample(left, bottom, channel) * (1.0 - tx) + sample(right, bottom, channel) * tx;
            let blended = upper * (1.0 - ty) + lower * ty;

            *value = blended.round().clamp(0.0, 255.0) as u8;
        }

        result
    }
}

/// Decoded FaceGen texture-morph file.
#[derive(Debug, Clone, PartialEq)]
pub struct EgtFile {
    /// Texture width in pixels.
    width: u32,

    /// Texture height in pixels.
    height: u32,

    /// Symmetric texture modes driven by `FGTS` coordinates.
    symmetric_modes: Vec<EgtMode>,

    /// Asymmetric texture modes, kept for completeness.
    asymmetric_modes: Vec<EgtMode>,
}

impl EgtFile {
    /// Parses one `FREGT003` file from archive bytes.
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let mut cursor = Cursor::new(bytes);

        read_magic(&mut cursor, "FREGT003", MAGIC)?;

        let height = cursor.u32("height")?;
        let width = cursor.u32("width")?;
        let symmetric_count = read_count(&mut cursor, "symmetric mode count")?;
        let asymmetric_count = read_count(&mut cursor, "asymmetric mode count")?;
        let _format = cursor.u32("format")?;
        cursor.skip(HEADER_FIELDS_BYTES - 20, "reserved texture header")?;

        if width == 0 || height == 0 || width > MAX_DIMENSION || height > MAX_DIMENSION {
            return Err(invalid("texture dimensions outside supported range"));
        }

        if symmetric_count > MAX_MODES || asymmetric_count > MAX_MODES {
            return Err(invalid("mode count exceeds limit"));
        }

        let stride = row_stride(width)?;
        let plane_bytes = usize::try_from(height)
            .ok()
            .and_then(|rows| rows.checked_mul(stride))
            .ok_or_else(|| invalid("texture plane size overflow"))?;
        let mode_bytes = plane_bytes
            .checked_mul(3)
            .and_then(|size| size.checked_add(4))
            .ok_or_else(|| invalid("texture mode size overflow"))?;
        let mode_count = symmetric_count
            .checked_add(asymmetric_count)
            .ok_or_else(|| invalid("mode count overflow"))?;
        let expected = mode_count
            .checked_mul(mode_bytes)
            .and_then(|size| size.checked_add(HEADER_BYTES))
            .ok_or_else(|| invalid("texture file size overflow"))?;

        if expected != bytes.len() {
            return Err(invalid("texture file size does not match declared modes"));
        }

        let symmetric_modes = read_modes(&mut cursor, symmetric_count, width, height, stride)?;
        let asymmetric_modes = read_modes(&mut cursor, asymmetric_count, width, height, stride)?;

        Ok(Self {
            width,
            height,
            symmetric_modes,
            asymmetric_modes,
        })
    }

    /// Returns the texture dimensions in pixels.
    #[must_use]
    pub const fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Returns the symmetric texture-mode count.
    #[must_use]
    pub fn symmetric_mode_count(&self) -> usize {
        self.symmetric_modes.len()
    }

    /// Returns the asymmetric texture-mode count.
    #[must_use]
    pub fn asymmetric_mode_count(&self) -> usize {
        self.asymmetric_modes.len()
    }

    /// Generates the modulation texture for one coordinate set.
    #[must_use]
    pub fn texture(&self, coordinates: &[f32]) -> EgtTexture {
        let width = self.width as usize;
        let height = self.height as usize;
        let stride = self.symmetric_modes.first().map_or(0, |mode| mode.stride);
        let mut accumulators = vec![0i64; width * height * 3];
        let count = self.symmetric_modes.len().min(TEXTURE_MODE_LIMIT);

        for (mode, coordinate) in self
            .symmetric_modes
            .iter()
            .take(count)
            .zip(coordinates.iter().copied())
        {
            let weight = coordinate_weight(coordinate);

            if weight == 0 {
                continue;
            }

            let factor = i64::from(scale_weight(mode.scale)) * i64::from(weight);

            for channel in 0..3 {
                let plane = &mode.channels[channel];

                for y in 0..height {
                    let row = &plane[y * stride..y * stride + width];
                    let base = y * width * 3;

                    for (x, sample) in row.iter().enumerate() {
                        accumulators[base + x * 3 + channel] += i64::from(*sample) * factor;
                    }
                }
            }
        }

        let mut rgb = Vec::with_capacity(accumulators.len());

        for accumulator in accumulators {
            let value = (accumulator as f32 / 65_536.0).clamp(-255.0, 255.0);
            let byte = ((value + 255.0) * 0.5).floor() as u8;

            rgb.push(byte);
        }

        EgtTexture {
            width: self.width,
            height: self.height,
            rgb,
        }
    }
}

/// Returns the aligned row stride for one EGT width.
fn row_stride(width: u32) -> Result<usize> {
    let width = usize::try_from(width).map_err(|_| invalid("texture width overflow"))?;

    Ok(width.div_ceil(8) * 8)
}

/// Reads one mode table from the cursor.
fn read_modes(
    cursor: &mut Cursor<'_>,
    count: usize,
    width: u32,
    height: u32,
    stride: usize,
) -> Result<Vec<EgtMode>> {
    let width = usize::try_from(width).map_err(|_| invalid("texture width overflow"))?;
    let height = usize::try_from(height).map_err(|_| invalid("texture height overflow"))?;
    let mut modes = Vec::with_capacity(count);

    for _ in 0..count {
        let scale = read_scale(cursor)?;
        let channels = [
            read_channel(cursor, width, height, stride)?,
            read_channel(cursor, width, height, stride)?,
            read_channel(cursor, width, height, stride)?,
        ];

        modes.push(EgtMode {
            scale,
            stride,
            channels,
        });
    }

    Ok(modes)
}

/// Reads one channel plane in stored bottom-up row order.
fn read_channel(
    cursor: &mut Cursor<'_>,
    width: usize,
    height: usize,
    stride: usize,
) -> Result<Vec<i8>> {
    let padding = stride - width;
    let mut plane = vec![0i8; height * stride];

    for row in 0..height {
        let stored = height - 1 - row;
        let start = stored * stride;
        let destination = &mut plane[start..start + width];

        for (index, byte) in cursor.take(width, "texture row")?.iter().enumerate() {
            destination[index] = *byte as i8;
        }

        if padding > 0 {
            cursor.skip(padding, "texture row padding")?;
        }
    }

    Ok(plane)
}

/// Converts one coordinate into its fixed-point mode weight.
fn coordinate_weight(value: f32) -> i32 {
    if !value.is_finite() {
        return 0;
    }

    (value * 256.0) as i32
}

/// Converts one mode scale into its fixed-point scale weight.
fn scale_weight(value: f32) -> i32 {
    (value * 256.0) as i32
}
