//! Image-space modifier records (`IMAD`) and colour key evaluation.

use openfnv_formats_esm::Signature;

use crate::bytes;
use crate::error::Result;
use crate::signature::{DNAM, EDID, NAM3, TNAM};

/// One timed RGBA colour key in an image-space modifier.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageSpaceColorKey {
    /// Key time in seconds, or a normalized effect time when overridden.
    pub time: f32,

    /// Red, green, blue and alpha channels.
    pub color: [f32; 4],
}

/// Fields decoded from an `IMAD` record.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ImageSpaceModifier {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Duration of an overridden effect, from `DNAM`.
    pub duration: f32,

    /// Whether the effect evaluates over its duration instead of at time zero.
    pub override_time: bool,

    /// Tint colour keys from `TNAM`.
    pub tint_keys: Vec<ImageSpaceColorKey>,

    /// Fade colour keys from `NAM3`.
    pub fade_keys: Vec<ImageSpaceColorKey>,
}

impl ImageSpaceModifier {
    /// Decodes an `IMAD` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut modifier = Self {
            duration: 1.0,
            ..Self::default()
        };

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
                _ => {}
            }
        }

        Ok(modifier)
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

/// Linearly interpolates the key surrounding `time`.
fn evaluate(keys: &[ImageSpaceColorKey], time: f32, default: [f32; 4]) -> [f32; 4] {
    let Some(first) = keys.first() else {
        return default;
    };

    if time <= first.time {
        return first.color;
    }

    for pair in keys.windows(2) {
        let Some(second) = pair.get(1) else {
            break;
        };
        let Some(first) = pair.first() else {
            break;
        };

        if time <= second.time {
            let span = second.time - first.time;

            if span.abs() <= f32::EPSILON {
                return second.color;
            }

            let amount = (time - first.time) / span;

            return [
                first.color[0] + (second.color[0] - first.color[0]) * amount,
                first.color[1] + (second.color[1] - first.color[1]) * amount,
                first.color[2] + (second.color[2] - first.color[2]) * amount,
                first.color[3] + (second.color[3] - first.color[3]) * amount,
            ];
        }
    }

    keys.last().map_or(default, |key| key.color)
}
