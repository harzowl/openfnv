//! Block parsing for KF controller sequences and interpolators.

use openfnv_core::{Offset, Quaternion};
use openfnv_formats_nif::{Block, Nif};

use crate::cursor::Reader;
use crate::error::{KfError, Result};
use crate::interpolator::{
    KfTransform, SplineChannel, SplineData, SplineTransform, TransformInterpolator, TransformKeys,
};
use crate::keys::{read_offset_keys, read_rotation_group, read_scalar_keys};
use crate::sequence::{ControllerTrack, KfSequence, TextKey};

/// Controlled-block reference record read from a sequence body.
struct RawTrack {
    /// Block index of the track's transform interpolator, or a negative value when absent.
    interpolator: i32,

    /// Blend priority byte.
    priority: u8,

    /// Controlled node name.
    node: String,

    /// NIF controller block type name used to select the animation channel.
    controller_type: Option<String>,

    /// Interpolator identifier name.
    interpolator_id: Option<String>,
}

/// Parses the root controller sequence block and all tracks it references.
pub(crate) fn parse_sequence(nif: &Nif) -> Result<KfSequence> {
    let block = find_block(nif, "NiControllerSequence").ok_or(KfError::MissingSequence)?;
    let mut reader = Reader::new(nif.block_body(block), "NiControllerSequence");
    let name = string(nif, reader.u32()?)?.unwrap_or_default();
    let count = reader.u32()? as usize;
    let _grow = reader.u32()?;
    let mut raw = Vec::with_capacity(count.min(4096));

    for _ in 0..count {
        raw.push(read_track_ref(nif, &mut reader)?);
    }

    let _weight = reader.f32()?;
    let text_keys_ref = reader.i32()?;
    let cycle_type = reader.u32()?;
    let frequency = reader.f32()?;
    let start_time = reader.f32()?;
    let stop_time = reader.f32()?;
    let _manager = reader.i32()?;
    let accum_root = string(nif, reader.u32()?)?;

    skip_anim_notes(nif, &mut reader)?;

    let text_keys = read_text_keys(nif, text_keys_ref)?;
    let mut tracks = Vec::with_capacity(raw.len());

    for entry in raw {
        tracks.push(build_track(nif, entry)?);
    }

    let duration = sequence_duration(start_time, stop_time, &text_keys);

    Ok(KfSequence {
        name,
        start_time,
        stop_time,
        duration,
        cycle_type,
        frequency,
        accum_root,
        tracks,
        text_keys,
    })
}

/// Finds the first block carrying one NIF type name.
fn find_block(nif: &Nif, type_name: &str) -> Option<Block> {
    nif.blocks()
        .iter()
        .copied()
        .find(|block| nif.block_type(*block) == Some(type_name))
}

/// Looks up a string-table entry, returning `None` for the `u32::MAX` sentinel.
fn string(nif: &Nif, index: u32) -> Result<Option<String>> {
    if index == u32::MAX {
        return Ok(None);
    }

    nif.strings()
        .get(index as usize)
        .cloned()
        .map(Some)
        .ok_or(KfError::InvalidString { index })
}

/// Skips the version-dependent animation-note references after the tail.
fn skip_anim_notes(nif: &Nif, reader: &mut Reader<'_>) -> Result<()> {
    let bs_version = nif.bs_version();

    if (24..=28).contains(&bs_version) {
        if reader.remaining() >= 4 {
            let _notes = reader.i32()?;
        }

        return Ok(());
    }

    if bs_version <= 28 || reader.remaining() < 2 {
        return Ok(());
    }

    let count = reader.u16()? as usize;

    for _ in 0..count {
        if reader.remaining() < 4 {
            break;
        }

        let _note = reader.i32()?;
    }

    Ok(())
}

/// Reads one 29-byte controlled-block record from the sequence body.
fn read_track_ref(nif: &Nif, reader: &mut Reader<'_>) -> Result<RawTrack> {
    let interpolator = reader.i32()?;
    let _controller = reader.i32()?;
    let priority = reader.u8()?;
    let node = string(nif, reader.u32()?)?.unwrap_or_default();
    let _property_type = reader.u32()?;
    let controller_type = string(nif, reader.u32()?)?;
    let _controller_id = reader.u32()?;
    let interpolator_id = string(nif, reader.u32()?)?;

    Ok(RawTrack {
        interpolator,
        priority,
        node,
        controller_type,
        interpolator_id,
    })
}

/// Resolves one controlled block's interpolator reference.
fn build_track(nif: &Nif, raw: RawTrack) -> Result<ControllerTrack> {
    let interpolator = if raw.interpolator < 0 {
        None
    } else {
        read_interpolator(nif, raw.interpolator as u32)?
    };

    Ok(ControllerTrack {
        node: raw.node,
        priority: raw.priority,
        controller_type: raw.controller_type,
        interpolator_id: raw.interpolator_id,
        interpolator,
    })
}

/// Parses one supported transform interpolator block.
fn read_interpolator(nif: &Nif, index: u32) -> Result<Option<Box<TransformInterpolator>>> {
    let Some(block) = nif.blocks().get(index as usize).copied() else {
        return Err(KfError::InvalidReference {
            block: "NiControllerSequence",
        });
    };

    match nif.block_type(block).unwrap_or("") {
        "NiTransformInterpolator" => Ok(Some(Box::new(read_transform_interpolator(nif, block)?))),
        "NiBSplineCompTransformInterpolator" => {
            Ok(Some(Box::new(read_spline_interpolator(nif, block)?)))
        }
        _ => Ok(None),
    }
}

/// Reads a `NiQuatTransform` from the current block cursor.
fn read_transform(reader: &mut Reader<'_>) -> Result<KfTransform> {
    let translation = reader.vec3()?;
    let rotation = reader.quat()?;
    let scale = reader.f32()?;
    let translation_offset = Offset {
        x: translation[0],
        y: translation[1],
        z: translation[2],
    };
    let quaternion = Quaternion {
        x: rotation[1],
        y: rotation[2],
        z: rotation[3],
        w: rotation[0],
    };

    Ok(KfTransform {
        translation: translation_offset,
        rotation: quaternion,
        scale,
        translation_valid: KfTransform::sane_vec(translation),
        rotation_valid: KfTransform::sane_vec(rotation),
        scale_valid: KfTransform::sane(scale),
    })
}

/// Parses a key-based transform interpolator and its optional key data.
fn read_transform_interpolator(nif: &Nif, block: Block) -> Result<TransformInterpolator> {
    let mut reader = Reader::new(nif.block_body(block), "NiTransformInterpolator");
    let default = read_transform(&mut reader)?;
    let data_ref = if reader.remaining() >= 4 {
        reader.i32()?
    } else {
        -1
    };
    let keys = if data_ref >= 0 {
        Some(read_transform_keys(nif, data_ref as usize)?)
    } else {
        None
    };

    Ok(TransformInterpolator {
        default,
        keys,
        spline: None,
    })
}

/// Parses a compact B-spline transform interpolator.
fn read_spline_interpolator(nif: &Nif, block: Block) -> Result<TransformInterpolator> {
    let mut reader = Reader::new(nif.block_body(block), "NiBSplineCompTransformInterpolator");
    let start = reader.f32()?;
    let stop = reader.f32()?;
    let spline_ref = reader.i32()?;
    let basis_ref = reader.i32()?;
    let default = read_transform(&mut reader)?;
    let translation_handle = reader.u32()?;
    let rotation_handle = reader.u32()?;
    let scale_handle = reader.u32()?;
    let translation = read_spline_channel(&mut reader, translation_handle)?;
    let rotation = read_spline_channel(&mut reader, rotation_handle)?;
    let scale = read_spline_channel(&mut reader, scale_handle)?;
    let (control_points, data) = read_spline_blocks(nif, spline_ref, basis_ref)?;

    Ok(TransformInterpolator {
        default,
        keys: None,
        spline: Some(SplineTransform {
            start,
            stop,
            control_points,
            data,
            translation,
            rotation,
            scale,
            default,
        }),
    })
}

/// Reads one spline channel's handle and dequantization range.
fn read_spline_channel(reader: &mut Reader<'_>, handle: u32) -> Result<SplineChannel> {
    Ok(SplineChannel {
        handle,
        offset: reader.f32()?,
        half_range: reader.f32()?,
    })
}

/// Reads the spline data and basis blocks referenced by an interpolator.
fn read_spline_blocks(nif: &Nif, spline_ref: i32, basis_ref: i32) -> Result<(usize, SplineData)> {
    let data = if spline_ref >= 0 {
        read_spline_data(nif, spline_ref as usize)?
    } else {
        SplineData::default()
    };
    let control_points = if basis_ref >= 0 {
        let block = *nif
            .blocks()
            .get(basis_ref as usize)
            .ok_or(KfError::InvalidReference {
                block: "NiBSplineCompTransformInterpolator",
            })?;
        let mut reader = Reader::new(nif.block_body(block), "NiBSplineBasisData");

        reader.u32()? as usize
    } else {
        0
    };

    Ok((control_points, data))
}

/// Reads float and compact control points from one `NiBSplineData` block.
fn read_spline_data(nif: &Nif, index: usize) -> Result<SplineData> {
    let block = *nif.blocks().get(index).ok_or(KfError::InvalidReference {
        block: "NiBSplineCompTransformInterpolator",
    })?;
    let mut reader = Reader::new(nif.block_body(block), "NiBSplineData");
    let float_count = reader.u32()? as usize;

    if float_count.saturating_mul(4) > reader.remaining() {
        return Err(eof("NiBSplineData", &reader));
    }

    let mut floats = Vec::with_capacity(float_count);

    for _ in 0..float_count {
        floats.push(reader.f32()?);
    }

    let compact_count = reader.u32()? as usize;

    if compact_count.saturating_mul(2) > reader.remaining() {
        return Err(eof("NiBSplineData", &reader));
    }

    let mut compact = Vec::with_capacity(compact_count);

    for _ in 0..compact_count {
        compact.push(reader.i16()?);
    }

    Ok(SplineData { floats, compact })
}

/// Builds an unexpected-end error for one block cursor.
fn eof(block: &'static str, reader: &Reader<'_>) -> KfError {
    KfError::UnexpectedEof {
        block,
        offset: reader.offset(),
    }
}

/// Reads rotation, translation and scale key groups from `NiTransformData`.
fn read_transform_keys(nif: &Nif, index: usize) -> Result<TransformKeys> {
    let block = *nif.blocks().get(index).ok_or(KfError::InvalidReference {
        block: "NiTransformInterpolator",
    })?;
    let mut reader = Reader::new(nif.block_body(block), "NiTransformData");
    let rotation_count = reader.u32()? as usize;
    let rotations = if rotation_count == 0 {
        Vec::new()
    } else {
        let kind = reader.u32()?;

        read_rotation_group(&mut reader, rotation_count, kind)?
    };
    let translations = read_offset_keys(&mut reader)?;
    let scales = read_scalar_keys(&mut reader)?;

    Ok(TransformKeys {
        rotations,
        translations,
        scales,
    })
}

/// Parses one `NiTextKeyExtraData` block.
fn read_text_keys(nif: &Nif, reference: i32) -> Result<Vec<TextKey>> {
    if reference < 0 {
        return Ok(Vec::new());
    }

    let block = *nif
        .blocks()
        .get(reference as usize)
        .ok_or(KfError::InvalidReference {
            block: "NiControllerSequence",
        })?;
    let mut reader = Reader::new(nif.block_body(block), "NiTextKeyExtraData");
    let _extra_name = reader.u32()?;
    let count = reader.u32()? as usize;

    if count > 4096 {
        return Err(eof("NiTextKeyExtraData", &reader));
    }

    let mut keys = Vec::with_capacity(count);

    for _ in 0..count {
        let time = reader.f32()?;
        let text = string(nif, reader.u32()?)?.unwrap_or_default();

        keys.push(TextKey { time, text });
    }

    Ok(keys)
}

/// Computes the effective playback span from the sequence tail and text keys.
fn sequence_duration(start: f32, stop: f32, keys: &[TextKey]) -> f32 {
    if start.is_finite() && stop.is_finite() && stop > start {
        return stop - start;
    }

    let end = keys.iter().map(|key| key.time).fold(start, f32::max);

    if end.is_finite() && end > start {
        end - start
    } else {
        0.0
    }
}
