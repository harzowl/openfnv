//! Emitter controller chain and birth-rate interpolation.

use crate::prelude::*;

use super::{BlockCursor, block_at, string_at};

/// Maximum controllers followed in one chain.
const MAX_CONTROLLERS: usize = 64;

/// Bytes in one quadratic key's two stored tangent terms.
const QUADRATIC_TANGENTS_BYTES: usize = 8;

/// Bytes in one TBC key's parameter block.
const TBC_PARAMETERS_BYTES: usize = 12;

/// Bytes in one key's time and value pair.
const KEY_TIME_VALUE_BYTES: usize = 8;

/// Interpolation kind stored on a float key list.
#[derive(Clone, Copy, PartialEq, Eq)]
enum KeyType {
    /// Quadratic tangents follow each key.
    Quadratic = 2,

    /// TBC parameters follow each key.
    Tbc = 3,

    /// Hold the previous key's value.
    Hold = 5,
}

impl KeyType {
    /// Decodes a stored key type, treating unknown and empty values as linear.
    const fn from_stored(kind: u32) -> Option<Self> {
        Some(match kind {
            2 => Self::Quadratic,
            3 => Self::Tbc,
            5 => Self::Hold,
            _ => return None,
        })
    }
}

/// The first emitter controller's fields.
pub(super) struct EmitterController {
    /// Modifier name the controller drives.
    pub(super) modifier: Option<String>,

    /// Birth rate interpolated at time zero.
    pub(super) birth_rate: f32,
}

/// One time and value pair from a `NiFloatData` key list.
///
/// The interpolation kind belongs to the whole list and lives on
/// `FloatInterpolator`.
struct FloatKey {
    /// Key time in seconds.
    time: f32,

    /// Key value.
    value: f32,
}

/// Parsed curve data for one float interpolator.
struct FloatInterpolator {
    /// Fallback value when the key list is empty.
    value: f32,

    /// Key interpolation kind, or `None` for linear and empty lists.
    kind: Option<KeyType>,

    /// Keys in file order.
    keys: Vec<FloatKey>,
}

impl FloatInterpolator {
    /// Evaluates the curve at `time`.
    fn sample(&self, time: f32) -> f32 {
        let Some(first) = self.keys.first() else {
            return self.value;
        };
        let Some(last) = self.keys.last() else {
            return self.value;
        };

        if time <= first.time {
            return first.value;
        }

        if time >= last.time {
            return last.value;
        }

        let pair = self.keys.windows(2).find(|pair| time <= pair[1].time);

        match pair {
            Some([left, right]) if self.kind == Some(KeyType::Hold) => left.value,
            Some([left, right]) => interpolate(left, right, time),
            _ => last.value,
        }
    }
}

/// Linearly blends two neighboring keys.
fn interpolate(left: &FloatKey, right: &FloatKey, time: f32) -> f32 {
    let span = right.time - left.time;

    if span.abs() <= f32::EPSILON {
        return right.value;
    }

    let share = ((time - left.time) / span).clamp(0.0, 1.0);

    left.value + (right.value - left.value) * share
}

impl EmitterController {
    /// Finds the first emitter controller in a system's controller chain.
    pub(super) fn first(nif: &Nif, mut next: Option<u32>) -> Result<Option<Self>> {
        let mut seen = 0usize;

        while let Some(block_index) = next {
            seen += 1;

            if seen > MAX_CONTROLLERS {
                return Ok(None);
            }

            let Some(block) = BlockCursor::for_block(nif, block_index)? else {
                return Ok(None);
            };
            let mut cursor = block.cursor;
            let kind = block.kind;
            next = optional_ref(&mut cursor, nif)?;

            let _flags = cursor.u16()?;
            let _frequency = cursor.f32()?;
            let _phase = cursor.f32()?;
            let _start = cursor.f32()?;
            let _stop = cursor.f32()?;
            let _target = cursor.u32()?;

            if kind == Some(BlockKind::EmitterController) {
                return emitter_controller_fields(nif, &mut cursor).map(Some);
            }
        }

        Ok(None)
    }
}

/// Reads the emitter controller's birth-rate and modifier references.
fn emitter_controller_fields(nif: &Nif, cursor: &mut Cursor<'_>) -> Result<EmitterController> {
    let birth_interpolator = optional_ref(cursor, nif)?;
    let modifier = string_at(nif, cursor.u32()?)?;
    let _active_interpolator = optional_ref(cursor, nif)?;
    let birth_rate = match birth_interpolator {
        Some(index) => float_interpolator(nif, index)?.sample(0.0),
        None => 0.0,
    };

    Ok(EmitterController {
        modifier,
        birth_rate,
    })
}

/// Parses a `NiFloatInterpolator` and its optional `NiFloatData` keys.
fn float_interpolator(nif: &Nif, index: u32) -> Result<FloatInterpolator> {
    let block = block_at(nif, index)?;

    if nif.block_kind(block) != Some(BlockKind::FloatInterpolator) {
        return Ok(FloatInterpolator {
            value: 0.0,
            kind: None,
            keys: Vec::new(),
        });
    }

    let mut cursor = Cursor::start(nif.block_body(block));
    let value = cursor.f32()?;
    let data_index = optional_ref(&mut cursor, nif)?;
    let Some(data_index) = data_index else {
        return Ok(FloatInterpolator {
            value,
            kind: None,
            keys: Vec::new(),
        });
    };
    let data_block = block_at(nif, data_index)?;

    if nif.block_kind(data_block) != Some(BlockKind::FloatData) {
        return Ok(FloatInterpolator {
            value,
            kind: None,
            keys: Vec::new(),
        });
    }

    let mut data = Cursor::start(nif.block_body(data_block));
    let key_count = data.u32()? as usize;

    if key_count == 0 {
        return Ok(FloatInterpolator {
            value,
            kind: None,
            keys: Vec::new(),
        });
    }

    let kind = KeyType::from_stored(data.u32()?);
    let key_bytes = KEY_TIME_VALUE_BYTES + key_extra_bytes(kind);
    data.ensure_count(key_count, key_bytes)?;

    let mut keys = Vec::with_capacity(key_count);

    for _ in 0..key_count {
        let time = data.f32()?;
        let value = data.f32()?;
        skip_key_extras(&mut data, kind)?;
        keys.push(FloatKey { time, value });
    }

    Ok(FloatInterpolator { value, kind, keys })
}

/// Returns the tangent or TBC bytes stored after one key of `kind`.
fn key_extra_bytes(kind: Option<KeyType>) -> usize {
    match kind {
        Some(KeyType::Quadratic) => QUADRATIC_TANGENTS_BYTES,
        Some(KeyType::Tbc) => TBC_PARAMETERS_BYTES,
        _ => 0,
    }
}

/// Skips the tangent or TBC data stored after one key.
fn skip_key_extras(cursor: &mut Cursor<'_>, kind: Option<KeyType>) -> Result<()> {
    let bytes = key_extra_bytes(kind);

    if bytes > 0 {
        let _ = cursor.take(bytes)?;
    }

    Ok(())
}
