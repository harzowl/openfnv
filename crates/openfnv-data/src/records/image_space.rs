//! Image-space base records (`IMGS`) and modifiers (`IMAD`).

use openfnv_formats_esm::Signature;

use crate::bytes;
use crate::error::Result;
use crate::signature::{DNAM, EDID, NAM3, TNAM};

/// The fixed image-space parameter data carried by `IMGS` and weather slots.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ImageSpaceParameterData {
    /// The first fifteen parameters (`First`).
    pub first: [f32; 15],

    /// The next three parameters (`Second`).
    pub second: [f32; 3],

    /// The next three parameters (`Third`).
    pub third: [f32; 3],

    /// The next four parameters (`Fourth`).
    pub fourth: [f32; 4],

    /// The twelve colour and cinematic parameters.
    ///
    /// Indices 0 to 3 are saturation, contrast pivot, contrast and
    /// brightness. Indices 4 to 7 are tint RGBA and 8 to 11 are fade RGBA.
    pub color_and_alpha: [f32; 12],

    /// Shader enable bits; bits 0 to 3 enable saturation, contrast, tint and
    /// brightness.
    pub shader_constants: u32,
}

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
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut space = Self::default();

        for (signature, data) in fields {
            if signature == EDID {
                space.editor_id = Some(bytes::text(signature, data)?);
            } else if signature == DNAM {
                space.parameters = parameter_data(data);
            }
        }

        Ok(space)
    }
}

/// Decodes one complete 152-byte parameter block, returning `None` on a
/// different payload size.
pub(crate) fn fixed_parameter_data(data: &[u8]) -> Option<ImageSpaceParameterData> {
    if data.len() != 152 {
        return None;
    }

    Some(parameter_data(data))
}

/// Decodes an `IMGS` `DNAM` payload.
///
/// Full 152-byte records hold the complete parameter structure. Shorter
/// records are expanded the way `TESImageSpace::Load` does: the first
/// fourteen floats are copied into `First`, `First[14]` becomes one, and the
/// remaining bytes shift one float later from `Second` onward. Bytes absent
/// from the file are zero when the payload is shorter than the structure.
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

    let float = |offset: usize| -> f32 {
        let bytes = &raw[offset..offset + 4];
        f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
    };
    let constants = &raw[148..152];

    ImageSpaceParameterData {
        first: std::array::from_fn(|index| float(index * 4)),
        second: std::array::from_fn(|index| float((15 + index) * 4)),
        third: std::array::from_fn(|index| float((18 + index) * 4)),
        fourth: std::array::from_fn(|index| float((21 + index) * 4)),
        color_and_alpha: std::array::from_fn(|index| float((25 + index) * 4)),
        shader_constants: u32::from_le_bytes([
            constants[0],
            constants[1],
            constants[2],
            constants[3],
        ]),
    }
}

/// One timed RGBA colour key in an image-space modifier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageSpaceColorKey {
    /// Key time in seconds, or a normalized effect time when overridden.
    pub time: f32,

    /// Red, green, blue and alpha channels.
    pub color: [f32; 4],
}

/// One timed float key in an image-space modifier row channel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageSpaceFloatKey {
    /// Key time in seconds, or a normalized effect time when overridden.
    pub time: f32,

    /// Parameter value at the key time.
    pub value: f32,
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

    /// Twenty-one by two parameter tracks from `IAD` rows and columns.
    pub rows: [[Vec<ImageSpaceFloatKey>; 2]; 21],

    /// Tint colour keys from `TNAM`.
    pub tint_keys: Vec<ImageSpaceColorKey>,

    /// Fade colour keys from `NAM3`.
    pub fade_keys: Vec<ImageSpaceColorKey>,
}

impl Default for ImageSpaceModifier {
    fn default() -> Self {
        Self {
            editor_id: None,
            duration: 1.0,
            override_time: false,
            rows: std::array::from_fn(|_| std::array::from_fn(|_| Vec::new())),
            tint_keys: Vec::new(),
            fade_keys: Vec::new(),
        }
    }
}

impl ImageSpaceModifier {
    /// Decodes an `IMAD` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut modifier = Self::default();

        for (signature, data) in fields {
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
                    if let Some((row, column)) = iad_slot(signature) {
                        modifier.rows[row][column] = float_keys(signature, data)?;
                    }
                }
            }
        }

        Ok(modifier)
    }

    /// Evaluates one parameter row and column at `time`.
    ///
    /// A missing track uses the modifier defaults: one in the multiplier
    /// column (column zero) and zero in the additive column (column one).
    #[must_use]
    pub fn row_at(&self, row: usize, column: usize, time: f32) -> f32 {
        if column >= 2 {
            return 0.0;
        }

        let fallback = if column == 0 { 1.0 } else { 0.0 };
        let Some(keys) = self.rows.get(row).and_then(|row| row.get(column)) else {
            return fallback;
        };

        evaluate_float(keys, time, fallback)
    }

    /// Evaluates the tint colour at `time`, defaulting to transparent white.
    #[must_use]
    pub fn tint_at(&self, time: f32) -> [f32; 4] {
        evaluate(&self.tint_keys, time, [1.0, 1.0, 1.0, 0.0])
    }

    /// Evaluates the fade colour at `time`, defaulting to transparent white.
    #[must_use]
    pub fn fade_at(&self, time: f32) -> [f32; 4] {
        evaluate(&self.fade_keys, time, [1.0, 1.0, 1.0, 0.0])
    }
}

/// Maps an `IAD` chunk signature to its row and column.
fn iad_slot(signature: Signature) -> Option<(usize, usize)> {
    let raw = signature.as_bytes();

    if raw.get(1..) != Some(b"IAD") {
        return None;
    }

    let selector = raw[0];
    let row = usize::from(selector & 0x3f);
    let column = usize::from(selector >> 6);

    (row < 21 && column < 2).then_some((row, column))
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
            time: bytes::f32_value(signature, &entry[..4])?,
            color: [
                bytes::f32_value(signature, &entry[4..8])?,
                bytes::f32_value(signature, &entry[8..12])?,
                bytes::f32_value(signature, &entry[12..16])?,
                bytes::f32_value(signature, &entry[16..20])?,
            ],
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
fn evaluate(keys: &[ImageSpaceColorKey], time: f32, default: [f32; 4]) -> [f32; 4] {
    interpolate(
        keys,
        time,
        |key| key.time,
        |key| key.color,
        |first: [f32; 4], second: [f32; 4], amount| {
            let mut color = [0.0f32; 4];

            for index in 0..4 {
                color[index] = first[index] + (second[index] - first[index]) * amount;
            }

            color
        },
    )
    .unwrap_or(default)
}
