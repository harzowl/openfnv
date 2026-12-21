//! Image-space base records (`IMGS`) and modifiers (`IMAD`).

use std::ops::{Deref, DerefMut};

use openfnv_core::{Rgba, Seconds};
use openfnv_formats_esm::Signature;

use crate::bytes;
use crate::error::Result;
use crate::records::parameter_data::{
    ImageSpaceBlocks, ImageSpaceFirst, ImageSpaceGrade, ImageSpaceParameterData, ImageSpaceQuad,
    ImageSpaceTriple,
};
use crate::signature::{DNAM, EDID, NAM3, TNAM};

/// An `IMGS` record: editor ID and its base parameter block.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImageSpace {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Base parameters from `DNAM`.
    pub parameters: ImageSpaceParameterData,
}

impl ImageSpace {
    /// Decodes an `IMGS` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = crate::RecordField<'a>>) -> Result<Self> {
        let mut space = Self::default();

        for crate::RecordField { signature, data } in fields {
            if signature == EDID {
                space.editor_id = Some(bytes::text(signature, data)?);
            } else if signature == DNAM {
                space.parameters = parameter_data(data);
            }
        }

        Ok(space)
    }
}

/// Decodes one complete 152-byte parameter block, or `None` for another size.
pub(crate) fn fixed_parameter_data(data: &[u8]) -> Option<ImageSpaceParameterData> {
    if data.len() != 152 {
        return None;
    }

    Some(parameter_data(data))
}

/// Decodes an `IMGS` `DNAM` data.
///
/// Full 152-byte records hold the complete parameter structure. Shorter
/// records are expanded the way `TESImageSpace::Load` does: the first
/// fourteen floats are copied into `First`, `First[14]` becomes one, and the
/// remaining bytes shift one float later from `Second` onward. Bytes absent
/// from the file are zero when the data is shorter than the structure.
fn parameter_data(data: &[u8]) -> ImageSpaceParameterData {
    let mut raw = [0u8; 152];

    if data.len() >= 152 {
        raw.copy_from_slice(&data[..152]);
    } else {
        let mut source = [0u8; 152];
        source[..data.len()].copy_from_slice(data);
        raw[..56].copy_from_slice(&source[..56]);
        raw[56..60].copy_from_slice(&1.0f32.to_le_bytes());
        raw[60..152].copy_from_slice(&source[56..148]);
    }

    ImageSpaceParameterData {
        blocks: ImageSpaceBlocks {
            first: first_parameters(&raw),
            second: triple_parameters(&raw, 60),
            third: triple_parameters(&raw, 72),
            fourth: quad_parameters(&raw, 84),
            shader_constants: u32::from_le_bytes([raw[148], raw[149], raw[150], raw[151]]),
        },
        color_and_alpha: grade_parameters(&raw),
    }
}

/// Reads one little-endian float at a byte offset in a parameter block.
fn block_float(raw: &[u8], offset: usize) -> f32 {
    let bytes = &raw[offset..offset + 4];

    f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
}

/// Decodes the first fifteen image-space parameters.
fn first_parameters(raw: &[u8]) -> ImageSpaceFirst {
    ImageSpaceFirst {
        eye_adapt_speed: block_float(raw, 0),
        blur_radius: block_float(raw, 4),
        reserved_first: block_float(raw, 8),
        emissive_multiplier: block_float(raw, 12),
        target_luminance: block_float(raw, 16),
        upper_luminance_clamp: block_float(raw, 20),
        bright_scale: block_float(raw, 24),
        bright_clamp: block_float(raw, 28),
        sky_brightness: block_float(raw, 32),
        luminance_ramp_min: block_float(raw, 36),
        luminance_ramp_max: block_float(raw, 40),
        sunlight_dimmer: block_float(raw, 44),
        grass_dimmer: block_float(raw, 48),
        tree_dimmer: block_float(raw, 52),
        reserved_last: block_float(raw, 56),
    }
}

/// Decodes one three-value image-space parameter group.
fn triple_parameters(raw: &[u8], offset: usize) -> ImageSpaceTriple {
    ImageSpaceTriple {
        first: block_float(raw, offset),
        second: block_float(raw, offset + 4),
        third: block_float(raw, offset + 8),
    }
}

/// Decodes one four-value image-space parameter group.
fn quad_parameters(raw: &[u8], offset: usize) -> ImageSpaceQuad {
    ImageSpaceQuad {
        first: block_float(raw, offset),
        second: block_float(raw, offset + 4),
        third: block_float(raw, offset + 8),
        fourth: block_float(raw, offset + 12),
    }
}

/// Decodes the colour and cinematic image-space parameters.
fn grade_parameters(raw: &[u8]) -> ImageSpaceGrade {
    ImageSpaceGrade {
        saturation: block_float(raw, 100),
        contrast_pivot: block_float(raw, 104),
        contrast: block_float(raw, 108),
        brightness: block_float(raw, 112),
        tint_red: block_float(raw, 116),
        tint_green: block_float(raw, 120),
        tint_blue: block_float(raw, 124),
        tint_alpha: block_float(raw, 128),
        fade_red: block_float(raw, 132),
        fade_green: block_float(raw, 136),
        fade_blue: block_float(raw, 140),
        fade_alpha: block_float(raw, 144),
    }
}

/// Time coordinate of one image-space keyframe.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ImageSpaceKeyTime {
    /// Key time in seconds, or a normalized effect time when overridden.
    pub time: f32,
}

/// One timed RGBA colour key in an image-space modifier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageSpaceColorKey {
    /// Key time in seconds, or a normalized effect time when overridden.
    pub timing: ImageSpaceKeyTime,

    /// Red, green, blue and alpha channels.
    pub color: Rgba,
}

impl Deref for ImageSpaceColorKey {
    type Target = ImageSpaceKeyTime;

    fn deref(&self) -> &Self::Target {
        &self.timing
    }
}

impl DerefMut for ImageSpaceColorKey {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.timing
    }
}

/// One timed float key in an image-space modifier row channel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageSpaceFloatKey {
    /// Key time in seconds, or a normalized effect time when overridden.
    pub time: f32,

    /// Parameter value at the key time.
    pub value: f32,
}

/// One parameter track's two columns.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImageSpaceTrackRow {
    /// Multiplier column.
    pub multiply: Vec<ImageSpaceFloatKey>,

    /// Additive column.
    pub add: Vec<ImageSpaceFloatKey>,
}

/// Selects one of a parameter track's two columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageSpaceColumn {
    /// Multiplier column, defaulting to one when absent.
    Multiply,

    /// Additive column, defaulting to zero when absent.
    Add,
}

/// Fields decoded from an `IMAD` record.
#[derive(Debug, Clone, PartialEq)]
pub struct ImageSpaceModifier {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Duration of an overridden effect, from `DNAM`.
    pub duration: f32,

    /// Whether the effect evaluates over its duration instead of at time zero.
    pub override_time: bool,

    /// Twenty-one parameter track rows from `IAD` rows and columns.
    pub rows: Vec<ImageSpaceTrackRow>,

    /// Tint colour keys from `TNAM`.
    pub tint_keys: Vec<ImageSpaceColorKey>,

    /// Colour keyframes for the fade overlay decoded from `NAM3`.
    pub fade_keys: Vec<ImageSpaceColorKey>,
}

impl Default for ImageSpaceModifier {
    fn default() -> Self {
        Self {
            editor_id: None,
            duration: 1.0,
            override_time: false,
            rows: vec![ImageSpaceTrackRow::default(); 21],
            tint_keys: Vec::new(),
            fade_keys: Vec::new(),
        }
    }
}

impl ImageSpaceModifier {
    /// Decodes an `IMAD` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = crate::RecordField<'a>>) -> Result<Self> {
        let mut modifier = Self::default();

        for crate::RecordField { signature, data } in fields {
            match signature {
                EDID => modifier.editor_id = Some(bytes::text(signature, data)?),
                DNAM => {
                    if data.len() >= 8 {
                        modifier.override_time = data[0] != 0;
                        modifier.duration = bytes::f32_value(signature, &data[4..8])?;
                    }
                }
                TNAM => modifier.tint_keys = color_keys(signature, data)?,
                NAM3 => modifier.fade_keys = color_keys(signature, data)?,
                _ => {
                    if let Some(slot) = iad_slot(signature) {
                        let keys = float_keys(signature, data)?;

                        match slot.column {
                            ImageSpaceColumn::Multiply => {
                                modifier.rows[slot.row].multiply = keys;
                            }
                            ImageSpaceColumn::Add => modifier.rows[slot.row].add = keys,
                        }
                    }
                }
            }
        }

        Ok(modifier)
    }

    /// Evaluates one parameter row and column at `time`.
    ///
    /// A missing track uses the modifier defaults: one in the multiplier
    /// column and zero in the additive column.
    #[must_use]
    pub fn row_at(&self, row: usize, column: ImageSpaceColumn, time: Seconds) -> f32 {
        let time = time.value();
        let fallback = match column {
            ImageSpaceColumn::Multiply => 1.0,
            ImageSpaceColumn::Add => 0.0,
        };
        let Some(track) = self.rows.get(row) else {
            return fallback;
        };
        let keys = match column {
            ImageSpaceColumn::Multiply => &track.multiply,
            ImageSpaceColumn::Add => &track.add,
        };

        evaluate_float(keys, time, fallback)
    }

    /// Evaluates the tint colour at `time`, defaulting to transparent white.
    #[must_use]
    pub fn tint_at(&self, time: Seconds) -> Rgba {
        evaluate(&self.tint_keys, time.value(), Rgba::transparent_white())
    }

    /// Evaluates the fade colour at `time`, defaulting to transparent white.
    #[must_use]
    pub fn fade_at(&self, time: Seconds) -> Rgba {
        evaluate(&self.fade_keys, time.value(), Rgba::transparent_white())
    }
}

/// Zero-based parameter track row validated below 21.
struct ImageSpaceRowIndex {
    /// Zero-based parameter track row, validated below 21.
    row: usize,
}

/// Row and column addressed by one `IAD` chunk signature.
struct ImageSpaceSlot {
    /// Zero-based parameter track row.
    row_index: ImageSpaceRowIndex,

    /// Track column selected by the top two signature bits.
    column: ImageSpaceColumn,
}

impl Deref for ImageSpaceSlot {
    type Target = ImageSpaceRowIndex;

    fn deref(&self) -> &Self::Target {
        &self.row_index
    }
}

/// Maps an `IAD` chunk signature to its row and column.
fn iad_slot(signature: Signature) -> Option<ImageSpaceSlot> {
    let raw = signature.to_raw_u32().to_le_bytes();

    if raw.get(1..) != Some(b"IAD") {
        return None;
    }

    let selector = raw[0];
    let row = usize::from(selector & 0x3f);
    let column = match selector >> 6 {
        0 => ImageSpaceColumn::Multiply,
        1 => ImageSpaceColumn::Add,
        _ => return None,
    };

    (row < 21).then_some(ImageSpaceSlot {
        row_index: ImageSpaceRowIndex { row },
        column,
    })
}

/// Reads eight-byte time/value keyframes.
fn float_keys(signature: Signature, data: &[u8]) -> Result<Vec<ImageSpaceFloatKey>> {
    let mut keys = Vec::with_capacity(data.len() / 8);

    for entry in data.as_chunks::<8>().0 {
        keys.push(ImageSpaceFloatKey {
            time: bytes::f32_value(signature, &entry[..4])?,
            value: bytes::f32_value(signature, &entry[4..8])?,
        });
    }

    Ok(keys)
}

/// Reads 20-byte time/RGBA keyframes.
fn color_keys(signature: Signature, data: &[u8]) -> Result<Vec<ImageSpaceColorKey>> {
    let mut keys = Vec::with_capacity(data.len() / 20);

    for entry in data.as_chunks::<20>().0 {
        keys.push(ImageSpaceColorKey {
            timing: ImageSpaceKeyTime {
                time: bytes::f32_value(signature, &entry[..4])?,
            },
            color: Rgba::new(
                bytes::f32_value(signature, &entry[4..8])?,
                bytes::f32_value(signature, &entry[8..12])?,
                bytes::f32_value(signature, &entry[12..16])?,
                bytes::f32_value(signature, &entry[16..20])?,
            ),
        });
    }

    Ok(keys)
}

/// Linearly interpolates one keyed value around `time`.
fn interpolate<K: Copy, V: Copy>(
    keys: &[K],
    time: f32,
    key_time: impl Fn(&K) -> f32,
    value: impl Fn(&K) -> V,
    mix: impl Fn(V, V, f32) -> V,
) -> Option<V> {
    let first = keys.first()?;

    if time <= key_time(first) {
        return Some(value(first));
    }

    for pair in keys.windows(2) {
        let Some(first) = pair.first() else {
            continue;
        };
        let Some(second) = pair.get(1) else {
            continue;
        };

        if time <= key_time(second) {
            let span = key_time(second) - key_time(first);

            if span.abs() <= f32::EPSILON {
                return Some(value(second));
            }

            let amount = (time - key_time(first)) / span;

            return Some(mix(value(first), value(second), amount));
        }
    }

    keys.last().map(value)
}

/// Linearly interpolates one float track.
fn evaluate_float(keys: &[ImageSpaceFloatKey], time: f32, default: f32) -> f32 {
    interpolate(
        keys,
        time,
        |key| key.time,
        |key| key.value,
        |first, second, amount| first + (second - first) * amount,
    )
    .unwrap_or(default)
}

/// Linearly interpolates one colour track.
fn evaluate(keys: &[ImageSpaceColorKey], time: f32, default: Rgba) -> Rgba {
    interpolate(
        keys,
        time,
        |key| key.time,
        |key| key.color,
        |first: Rgba, second: Rgba, amount| {
            let channel = |a: f32, b: f32| a + (b - a) * amount;

            Rgba::new(
                channel(first.red, second.red),
                channel(first.green, second.green),
                channel(first.blue, second.blue),
                channel(first.alpha, second.alpha),
            )
        },
    )
    .unwrap_or(default)
}
