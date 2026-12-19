//! Timed key group readers for KF transform data.

use openfnv_core::{Offset, Quaternion};

use crate::cursor::Reader;
use crate::error::Result;
use crate::interpolator::{FloatKey, QuatKey, Vec3Key};

/// Reads a quaternion or XYZ rotation key group.
pub(crate) fn read_rotation_group(
    reader: &mut Reader<'_>,
    count: usize,
    kind: u32,
) -> Result<Vec<QuatKey>> {
    if kind == 4 {
        for _ in 0..3 {
            let _group = read_scalar_keys(reader)?;
        }

        return Ok(Vec::new());
    }

    let raw = read_key_payload(count, kind, (0, 12), reader, |source| {
        let value = source.quat()?;

        Ok(Quaternion {
            x: value[1],
            y: value[2],
            z: value[3],
            w: value[0],
        })
    })?;

    Ok(raw
        .into_iter()
        .map(|(time, rotation)| QuatKey { time, rotation })
        .collect())
}

/// Reads a translation key group and converts entries to offsets.
pub(crate) fn read_offset_keys(reader: &mut Reader<'_>) -> Result<Vec<Vec3Key>> {
    let convert = |source: &mut Reader<'_>| -> Result<Offset> {
        let value = source.vec3()?;

        Ok(Offset {
            x: value[0],
            y: value[1],
            z: value[2],
        })
    };
    let raw = read_group(reader, convert, (24, 12))?;

    Ok(raw
        .into_iter()
        .map(|(time, translation)| Vec3Key { time, translation })
        .collect())
}

/// Reads a scalar key group.
pub(crate) fn read_scalar_keys(reader: &mut Reader<'_>) -> Result<Vec<FloatKey>> {
    let raw = read_group(reader, |source| source.f32(), (8, 12))?;

    Ok(raw
        .into_iter()
        .map(|(time, value)| FloatKey { time, value })
        .collect())
}

/// Reads a key group header and then its timed values.
pub(crate) fn read_group<T>(
    reader: &mut Reader<'_>,
    value: impl FnMut(&mut Reader<'_>) -> Result<T>,
    skips: (usize, usize),
) -> Result<Vec<(f32, T)>> {
    let count = reader.u32()? as usize;

    if count == 0 {
        return Ok(Vec::new());
    }

    let kind = reader.u32()?;

    read_key_payload(count, kind, skips, reader, value)
}

/// Reads timed keys with tangent bytes skipped for the interpolation kind.
fn read_key_payload<T, F>(
    count: usize,
    kind: u32,
    skips: (usize, usize),
    reader: &mut Reader<'_>,
    mut read_value: F,
) -> Result<Vec<(f32, T)>>
where
    F: FnMut(&mut Reader<'_>) -> Result<T>,
{
    let mut keys = Vec::with_capacity(count);

    for _ in 0..count {
        let time = reader.f32()?;
        let value = read_value(reader)?;
        let skip = match kind {
            2 => skips.0,
            3 => skips.1,
            _ => 0,
        };

        if skip > 0 {
            reader.skip(skip)?;
        }

        keys.push((time, value));
    }

    Ok(keys)
}
