//! Property-block body parsers.

use super::super::super::error::Result;
use super::super::super::reader::Cursor;
use super::super::super::table::BlockTable;
use super::super::super::types::{
    AlphaFunction, AlphaState, BlockId, CompareFunction, DepthState, DrawMode, ShadeMode,
    StencilState,
};
use super::super::object::read_object_net;
use super::{MaterialPropertyData, NoLightingData, ShaderLightingData, TextureMaps};

/// Bit 0: alpha blending is enabled.
const ALPHA_BLEND: u16 = 0x0001;

/// Bits 1 through 4: source blend factor.
const ALPHA_SOURCE_MASK: u16 = 0x001E;

/// Shift for the source blend factor.
const ALPHA_SOURCE_SHIFT: u16 = 1;

/// Bits 5 through 8: destination blend factor.
const ALPHA_DESTINATION_MASK: u16 = 0x01E0;

/// Shift for the destination blend factor.
const ALPHA_DESTINATION_SHIFT: u16 = 5;

/// Bit 9: alpha testing is enabled.
const ALPHA_TEST: u16 = 0x0200;

/// Bits 10 through 12: alpha test function.
const ALPHA_TEST_MASK: u16 = 0x1C00;

/// Shift for the alpha test function.
const ALPHA_TEST_SHIFT: u16 = 10;

/// Bit 13: skip alpha sorting.
const ALPHA_NO_SORT: u16 = 0x2000;

/// Bit 0: stencil testing is enabled.
const STENCIL_ENABLED: u16 = 0x0001;

/// Bits 10 and 11: draw mode.
const STENCIL_DRAW_MASK: u16 = 0x0C00;

/// Shift for the draw mode.
const STENCIL_DRAW_SHIFT: u16 = 10;

/// Bit 0: depth test is enabled.
const DEPTH_TEST: u16 = 0x0001;

/// Bit 1: depth writes are enabled.
const DEPTH_WRITE: u16 = 0x0002;

/// Bits 2 through 4: depth comparison function.
const DEPTH_FUNCTION_MASK: u16 = 0x003C;

/// Shift for the depth comparison function.
const DEPTH_FUNCTION_SHIFT: u16 = 2;

/// Bit 0: specular response is enabled.
const SPECULAR_ENABLED: u16 = 0x0001;

/// Bit 0: shading uses interpolated normals.
const SHADE_SMOOTH: u16 = 0x0001;

/// Padding after a `TexDesc` source when a texture transform follows.
const TEXTURE_TRANSFORM_BYTES: usize = 32;

/// Number of floats in a 2x2 texture matrix.
const MATRIX22_FLOATS: usize = 4;

/// Size of the `FormatPrefs` record in `NiSourceTexture`.
const FORMAT_PREFS_BYTES: usize = 12;

/// Slot count where the bump map becomes present.
const BUMP_SLOT: u32 = 5;

/// Slot count where the normal map becomes present.
const NORMAL_SLOT: u32 = 6;

/// Slot count where the parallax map becomes present.
const PARALLAX_SLOT: u32 = 7;

/// First decal slot in the map list.
const DECAL_FIRST_SLOT: u32 = 8;

/// Number of decal slots.
const DECAL_COUNT: u32 = 4;

/// The standard six texture-set slots.
const TEXTURE_SET_SLOTS: usize = 6;

/// Reads `NiMaterialProperty` for Bethesda streams 26 and newer.
pub(crate) fn material_property(cursor: &mut Cursor<'_>) -> Result<MaterialPropertyData> {
    read_object_net(cursor)?;

    Ok(MaterialPropertyData {
        specular: cursor.read_vector3()?,
        emissive: cursor.read_vector3()?,
        glossiness: cursor.read_f32()?,
        alpha: cursor.read_f32()?,
        emissive_multiplier: cursor.read_f32()?,
    })
}

/// Reads the legacy texturing maps needed by the fallback path.
pub(crate) fn texturing_property(cursor: &mut Cursor<'_>) -> Result<TextureMaps> {
    read_object_net(cursor)?;

    let _flags = cursor.read_u16()?;
    let texture_count = cursor.read_u32()?;

    let base = read_map(cursor)?;
    let _dark = read_map(cursor)?;
    let _detail = read_map(cursor)?;
    let _gloss = read_map(cursor)?;
    let glow = read_map(cursor)?;
    let height = read_bump_map(cursor, texture_count)?;
    let normal = read_optional_map(cursor, texture_count, NORMAL_SLOT)?;

    read_parallax(cursor, texture_count)?;
    read_decals(cursor, texture_count)?;
    read_shader_maps(cursor)?;

    Ok(TextureMaps {
        base,
        normal,
        glow,
        height,
    })
}

/// Reads one map presence byte and its optional texture description.
fn read_map(cursor: &mut Cursor<'_>) -> Result<Option<BlockId>> {
    if cursor.read_u8()? == 0 {
        return Ok(None);
    }

    read_texture_description(cursor)
}

/// Reads a map that only exists when `texture_count` is greater than `slot`.
fn read_optional_map(
    cursor: &mut Cursor<'_>,
    texture_count: u32,
    slot: u32,
) -> Result<Option<BlockId>> {
    if texture_count > slot {
        read_map(cursor)
    } else {
        Ok(None)
    }
}

/// Reads the bump map record, including its luma and matrix extras.
fn read_bump_map(cursor: &mut Cursor<'_>, texture_count: u32) -> Result<Option<BlockId>> {
    if texture_count <= BUMP_SLOT || cursor.read_u8()? == 0 {
        return Ok(None);
    }

    let map = read_texture_description(cursor)?;
    let _luma_scale = cursor.read_f32()?;
    let _luma_offset = cursor.read_f32()?;
    skip_matrix22(cursor)?;

    Ok(map)
}

/// Reads the parallax map when the texture count includes it.
fn read_parallax(cursor: &mut Cursor<'_>, texture_count: u32) -> Result<()> {
    if texture_count > PARALLAX_SLOT && cursor.read_u8()? != 0 {
        let _map = read_texture_description(cursor)?;
        let _offset = cursor.read_f32()?;
    }

    Ok(())
}

/// Reads and discards the four decal slots.
fn read_decals(cursor: &mut Cursor<'_>, texture_count: u32) -> Result<()> {
    for slot in DECAL_FIRST_SLOT..DECAL_FIRST_SLOT + DECAL_COUNT {
        if texture_count > slot {
            let _map = read_map(cursor)?;
        }
    }

    Ok(())
}

/// Reads and discards the shader texture list.
fn read_shader_maps(cursor: &mut Cursor<'_>) -> Result<()> {
    let count = cursor.read_u32()?;

    for _ in 0..count {
        if cursor.read_u8()? != 0 {
            let _map = read_texture_description(cursor)?;
            let _map_id = cursor.read_u32()?;
        }
    }

    Ok(())
}

/// Reads a texture description and returns its source texture.
fn read_texture_description(cursor: &mut Cursor<'_>) -> Result<Option<BlockId>> {
    let source = cursor.read_ref()?;
    let _flags = cursor.read_u16()?;

    if cursor.read_u8()? != 0 {
        cursor.skip(TEXTURE_TRANSFORM_BYTES)?;
    }

    Ok(source)
}

/// Skips a 2x2 matrix stored as four floats.
fn skip_matrix22(cursor: &mut Cursor<'_>) -> Result<()> {
    for _ in 0..MATRIX22_FLOATS {
        let _value = cursor.read_f32()?;
    }

    Ok(())
}

/// Reads `BSShaderPPLightingProperty` for the Fallout streams.
pub(crate) fn shader_pp(cursor: &mut Cursor<'_>) -> Result<ShaderLightingData> {
    let (flags, flags_2) = read_shader_prefix(cursor)?;
    let texture_set = cursor.read_ref()?;
    let _refraction_strength = cursor.read_f32()?;
    let _refraction_fire_period = cursor.read_i32()?;
    let _parallax_max_passes = cursor.read_f32()?;
    let _parallax_scale = cursor.read_f32()?;

    Ok(ShaderLightingData {
        flags,
        flags_2,
        texture_set,
    })
}

/// Reads `BSShaderNoLightingProperty`.
pub(crate) fn no_lighting(cursor: &mut Cursor<'_>) -> Result<NoLightingData> {
    let (flags, flags_2) = read_shader_prefix(cursor)?;
    let file_name = cursor.read_sized_string()?;

    Ok(NoLightingData {
        file_name: non_empty(file_name),
        flags,
        flags_2,
    })
}

/// Reads the `BSShaderProperty` and clamp-mode fields shared by both shaders.
fn read_shader_prefix(cursor: &mut Cursor<'_>) -> Result<(u32, u32)> {
    read_object_net(cursor)?;
    // `BSShaderProperty` inherits `NiShadeProperty`, whose flags word sits
    // between the object metadata and the shader fields.
    let _shade_flags = cursor.read_u16()?;
    let _shader_type = cursor.read_u32()?;
    let flags = cursor.read_u32()?;
    let flags_2 = cursor.read_u32()?;
    let _environment_scale = cursor.read_f32()?;
    let _clamp_mode = cursor.read_u32()?;

    Ok((flags, flags_2))
}

/// Reads `BSShaderTextureSet`.
pub(crate) fn texture_set(cursor: &mut Cursor<'_>) -> Result<Vec<String>> {
    let count = cursor.read_u32()?;
    let mut textures = Vec::with_capacity(TEXTURE_SET_SLOTS.min(count as usize));

    for _ in 0..count {
        textures.push(cursor.read_sized_string()?);
    }

    Ok(textures)
}

/// Reads `NiSourceTexture` and resolves its fixed-string file name.
pub(crate) fn source_texture(cursor: &mut Cursor<'_>, table: &BlockTable) -> Result<String> {
    read_object_net(cursor)?;

    let _use_external = cursor.read_u8()?;
    let file_name = cursor.read_string_index()?;
    let _pixel_data = cursor.read_ref()?;
    cursor.skip(FORMAT_PREFS_BYTES)?;

    let _is_static = cursor.read_u8()?;
    let _direct_render = cursor.read_u8()?;
    let _persist_render_data = cursor.read_u8()?;

    Ok(table.fixed_string(file_name).unwrap_or("").to_string())
}

/// Reads `NiAlphaProperty`.
pub(crate) fn alpha(cursor: &mut Cursor<'_>) -> Result<AlphaState> {
    read_object_net(cursor)?;

    let flags = cursor.read_u16()?;
    let threshold = cursor.read_u8()?;

    Ok(AlphaState {
        blending: flags & ALPHA_BLEND != 0,
        source: AlphaFunction::from_raw((flags & ALPHA_SOURCE_MASK) >> ALPHA_SOURCE_SHIFT),
        destination: AlphaFunction::from_raw(
            (flags & ALPHA_DESTINATION_MASK) >> ALPHA_DESTINATION_SHIFT,
        ),
        alpha_test: flags & ALPHA_TEST != 0,
        test_function: CompareFunction::from_raw((flags & ALPHA_TEST_MASK) >> ALPHA_TEST_SHIFT),
        threshold,
        no_sort: flags & ALPHA_NO_SORT != 0,
    })
}

/// Reads `NiStencilProperty`.
pub(crate) fn stencil(cursor: &mut Cursor<'_>) -> Result<StencilState> {
    read_object_net(cursor)?;

    let flags = cursor.read_u16()?;
    let reference = cursor.read_u32()?;
    let mask = cursor.read_u32()?;

    Ok(StencilState {
        enabled: flags & STENCIL_ENABLED != 0,
        reference,
        mask,
        draw_mode: DrawMode::from_raw((flags & STENCIL_DRAW_MASK) >> STENCIL_DRAW_SHIFT),
    })
}

/// Reads `NiZBufferProperty`.
pub(crate) fn zbuffer(cursor: &mut Cursor<'_>) -> Result<DepthState> {
    read_object_net(cursor)?;

    let flags = cursor.read_u16()?;

    Ok(DepthState {
        test: flags & DEPTH_TEST != 0,
        write: flags & DEPTH_WRITE != 0,
        test_function: CompareFunction::from_raw(
            (flags & DEPTH_FUNCTION_MASK) >> DEPTH_FUNCTION_SHIFT,
        ),
    })
}

/// Reads `NiSpecularProperty`.
pub(crate) fn specular(cursor: &mut Cursor<'_>) -> Result<bool> {
    read_object_net(cursor)?;

    let flags = cursor.read_u16()?;

    Ok(flags & SPECULAR_ENABLED != 0)
}

/// Reads `NiShadeProperty`.
pub(crate) fn shade(cursor: &mut Cursor<'_>) -> Result<ShadeMode> {
    read_object_net(cursor)?;

    let flags = cursor.read_u16()?;

    Ok(if flags & SHADE_SMOOTH != 0 {
        ShadeMode::Smooth
    } else {
        ShadeMode::Hard
    })
}

/// Drops an empty texture path.
fn non_empty(value: String) -> Option<String> {
    if value.is_empty() { None } else { Some(value) }
}
