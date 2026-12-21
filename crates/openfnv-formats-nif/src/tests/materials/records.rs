//! Shader and material tests.

use super::super::*;
use openfnv_core::Rgb;

#[test]
fn parses_a_shader() {
    let nif = one_block(b"BSShaderPPLightingProperty\0", &shader_body());
    let shader = nif
        .parse_shader(nif.blocks()[0])
        .expect("parse")
        .expect("shader");

    assert_eq!(shader.property_flags, 1);
    assert_eq!(shader.kind, 1);
    assert_eq!(shader.flags, 0x100);
    assert_eq!(shader.second_shader_flags, 0x0001_8200);
    assert_eq!(shader.environment_scale, 1.0);
    assert_eq!(shader.clamp_mode, 3);
    assert_eq!(shader.texture_set, None);
    assert_eq!(shader.parallax_max_passes, 4.0);
}

fn sky_shader_body() -> Vec<u8> {
    let mut body = Vec::new();

    shader_prefix(&mut body, 1.5);
    push_u32(&mut body, 3);
    push_u32_string(&mut body, b"textures\\sky\\clouds.dds\0");
    push_u32(&mut body, 3);

    body
}

#[test]
fn parses_a_sky_shader_property() {
    let nif = one_block(b"SkyShaderProperty\0", &sky_shader_body());
    let sky = nif
        .parse_sky_shader(nif.blocks()[0])
        .expect("parse")
        .expect("sky shader");

    assert_eq!(sky.property_flags, 1);
    assert_eq!(sky.shader_type, 1);
    assert_eq!(sky.shader_flags, 0x100);
    assert_eq!(sky.second_shader_flags, 0x0001_8200);
    assert_eq!(sky.environment_scale, 1.5);
    assert_eq!(sky.sky_type, 3);
    assert_eq!(sky.texture, "textures\\sky\\clouds.dds");
    assert_eq!(sky.kind, 3);
}

#[test]
fn parses_a_material_property() {
    let nif = one_block(b"NiMaterialProperty\0", &material_body());
    let material = nif
        .parse_material_property(nif.blocks()[0])
        .expect("parse")
        .expect("material");

    assert_eq!(material.specular, Rgb::new(0.1, 0.2, 0.3));
    assert_eq!(material.emissive, Rgb::new(0.4, 0.5, 0.6));
    assert_eq!(material.shading.glossiness, 60.0);
    assert_eq!(material.shading.alpha, 0.5);
    assert_eq!(material.shading.emissive_multiplier, 2.0);
}

#[test]
fn parses_a_texture_set() {
    let nif = one_block(b"BSShaderTextureSet\0", &texture_set_body());
    let textures = nif
        .parse_texture_set(nif.blocks()[0])
        .expect("parse")
        .expect("textures");

    assert_eq!(textures.paths, ["textures\\a.dds", "textures\\b.dds"]);
}

fn no_lighting_body() -> Vec<u8> {
    let mut body = Vec::new();

    object_prefix(&mut body);
    push_u16(&mut body, 1);
    push_u32(&mut body, 33);
    push_u32(&mut body, 0x100);
    push_u32(&mut body, 0x200);
    push_f32(&mut body, 1.0);
    push_u32(&mut body, 3);
    push_u32_string(&mut body, b"textures\\effects\\Vulture01.dds\0");

    body
}

fn source_texture_body(name: u32) -> Vec<u8> {
    let mut body = Vec::new();

    object_prefix(&mut body);
    body.push(1);
    push_u32(&mut body, name);
    push_u32(&mut body, u32::MAX);
    body.extend_from_slice(&[0; 12]);
    body.extend_from_slice(&[1, 1, 0]);

    body
}

fn texturing_body(source: u32) -> Vec<u8> {
    let mut body = Vec::new();

    object_prefix(&mut body);
    push_u16(&mut body, 0);
    push_u32(&mut body, 1);
    body.push(1);
    push_u32(&mut body, source);
    push_u16(&mut body, 0);
    body.push(0);
    body.extend_from_slice(&[0, 0, 0, 0]);
    push_u32(&mut body, 0);

    body
}

#[test]
fn parses_a_no_lighting_property() {
    let nif = one_block(b"BSShaderNoLightingProperty\0", &no_lighting_body());
    let property = nif
        .parse_no_lighting_property(nif.blocks()[0])
        .expect("parse")
        .expect("no lighting");

    assert_eq!(property.shader_type, 33);
    assert_eq!(property.clamp_mode, 3);
    assert_eq!(
        property.texture.as_deref(),
        Some("textures\\effects\\Vulture01.dds")
    );
}

#[test]
fn parses_a_source_texture() {
    let nif = one_block(b"NiSourceTexture\0", &source_texture_body(0));
    let texture = nif
        .parse_source_texture(nif.blocks()[0])
        .expect("parse")
        .expect("source texture");

    assert_eq!(texture.path.as_deref(), Some("Root"));
}

#[test]
fn parses_a_texturing_property() {
    let bytes = multi_nif(
        &[b"NiTexturingProperty\0", b"NiSourceTexture\0"],
        &[0, 1],
        &[&texturing_body(1), &source_texture_body(0)],
        0,
    );
    let nif = Nif::from_bytes(bytes).expect("nif");
    let maps = nif
        .parse_texturing_property(nif.blocks()[0])
        .expect("parse")
        .expect("texturing");

    assert_eq!(maps.base.as_deref(), Some("Root"));
    assert!(maps.normal.is_none());
    assert!(maps.glow.is_none());
    assert!(maps.height.is_none());
}
