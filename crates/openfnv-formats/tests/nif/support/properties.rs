//! Property-block body builders.

use super::{NifBuilder, property_prefix, write_floats};

/// Empty slots between the base map and the normal map.
const EMPTY_MAPS_BEFORE_NORMAL: usize = 5;

/// Builds a `NiMaterialProperty` body.
pub fn material_property_body(builder: &mut NifBuilder, alpha: f32) -> Vec<u8> {
    let mut bytes = property_prefix(builder);
    write_floats(&mut bytes, &[0.5, 0.4, 0.3]);
    write_floats(&mut bytes, &[0.1, 0.2, 0.3]);
    bytes.extend_from_slice(&8.0f32.to_le_bytes());
    bytes.extend_from_slice(&alpha.to_le_bytes());
    bytes.extend_from_slice(&2.0f32.to_le_bytes());

    bytes
}

/// Builds a `BSShaderPPLightingProperty` body.
pub fn shader_pp_body(builder: &mut NifBuilder, texture_set: u32) -> Vec<u8> {
    let mut bytes = property_prefix(builder);
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&0x8000_0001u32.to_le_bytes());
    bytes.extend_from_slice(&0x0000_0021u32.to_le_bytes());
    bytes.extend_from_slice(&1.0f32.to_le_bytes());
    bytes.extend_from_slice(&3u32.to_le_bytes());
    bytes.extend_from_slice(&texture_set.to_le_bytes());
    bytes.extend_from_slice(&0.0f32.to_le_bytes());
    bytes.extend_from_slice(&0i32.to_le_bytes());
    bytes.extend_from_slice(&4.0f32.to_le_bytes());
    bytes.extend_from_slice(&1.0f32.to_le_bytes());

    bytes
}

/// Builds a `BSShaderNoLightingProperty` body.
pub fn no_lighting_body(builder: &mut NifBuilder, path: &str) -> Vec<u8> {
    let mut bytes = property_prefix(builder);
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&33u32.to_le_bytes());
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes.extend_from_slice(&1.0f32.to_le_bytes());
    bytes.extend_from_slice(&3u32.to_le_bytes());
    bytes.extend_from_slice(&(path.len() as u32).to_le_bytes());
    bytes.extend_from_slice(path.as_bytes());
    bytes.extend_from_slice(&[0u8; 16]);

    bytes
}

/// Builds a `BSShaderTextureSet` body from length-prefixed paths.
pub fn texture_set_body(paths: &[&str]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&(paths.len() as u32).to_le_bytes());

    for path in paths {
        bytes.extend_from_slice(&(path.len() as u32).to_le_bytes());
        bytes.extend_from_slice(path.as_bytes());
    }

    bytes
}

/// Builds a `NiTexturingProperty` body with base and normal maps.
pub fn texturing_property_body(
    builder: &mut NifBuilder,
    base: Option<u32>,
    normal: Option<u32>,
) -> Vec<u8> {
    let mut bytes = property_prefix(builder);
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.extend_from_slice(&7u32.to_le_bytes());
    write_map(&mut bytes, base);
    write_empty_maps(&mut bytes, EMPTY_MAPS_BEFORE_NORMAL);
    write_map(&mut bytes, normal);
    bytes.extend_from_slice(&0u32.to_le_bytes());

    bytes
}

/// Writes a run of absent map records.
fn write_empty_maps(bytes: &mut Vec<u8>, count: usize) {
    for _ in 0..count {
        write_map(bytes, None);
    }
}

/// Writes one texturing map record.
fn write_map(bytes: &mut Vec<u8>, source: Option<u32>) {
    match source {
        Some(source) => {
            bytes.push(1);
            write_texture_description(bytes, source);
        }
        None => bytes.push(0),
    }
}

/// Writes one texture description.
fn write_texture_description(bytes: &mut Vec<u8>, source: u32) {
    bytes.extend_from_slice(&source.to_le_bytes());
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.push(0);
}

/// Builds a `NiSourceTexture` body.
pub fn source_texture_body(builder: &mut NifBuilder, path: u32) -> Vec<u8> {
    let mut bytes = property_prefix(builder);
    bytes.push(1);
    bytes.extend_from_slice(&path.to_le_bytes());
    bytes.extend_from_slice(&u32::MAX.to_le_bytes());
    bytes.extend_from_slice(&[0u8; 12]);
    bytes.extend_from_slice(&[1, 1, 0]);

    bytes
}

/// Builds a `NiAlphaProperty` body.
pub fn alpha_body(builder: &mut NifBuilder, flags: u16, threshold: u8) -> Vec<u8> {
    let mut bytes = property_prefix(builder);
    bytes.extend_from_slice(&flags.to_le_bytes());
    bytes.push(threshold);

    bytes
}

/// Builds a `NiStencilProperty` body.
pub fn stencil_body(builder: &mut NifBuilder, flags: u16, reference: u32, mask: u32) -> Vec<u8> {
    let mut bytes = property_prefix(builder);
    bytes.extend_from_slice(&flags.to_le_bytes());
    bytes.extend_from_slice(&reference.to_le_bytes());
    bytes.extend_from_slice(&mask.to_le_bytes());

    bytes
}

/// Builds a `NiZBufferProperty` body.
pub fn zbuffer_body(builder: &mut NifBuilder, flags: u16) -> Vec<u8> {
    let mut bytes = property_prefix(builder);
    bytes.extend_from_slice(&flags.to_le_bytes());

    bytes
}
