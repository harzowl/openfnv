//! Missing-texture fallback tests.

use super::super::*;

/// Wraps one shader in a material whose texture slot points at a missing file.
fn missing_texture_material(shader: Shader) -> RenderMaterial {
    RenderMaterial::from_nif(&Material {
        shader: Some(shader),
        textures: Some(TextureSet {
            paths: vec!["textures\\missing.dds".to_string()],
        }),
        ..Material::default()
    })
}

#[test]
fn missing_texture_fallback_uses_the_engine_default_maps() {
    let mut lit_shader = shader(1);
    lit_shader.texture_set = Some(0);

    let lit = missing_texture_material(lit_shader.clone());

    assert_eq!(
        lit.missing_texture_color,
        openfnv_core::ByteRgba::new(0x80, 0x80, 0xff, 0xff)
    );
    assert!(lit.has_texture_path());

    let mut gloss_shader = lit_shader;
    gloss_shader.flags = 0x80;

    let gloss = missing_texture_material(gloss_shader);

    assert_eq!(
        gloss.missing_texture_color,
        openfnv_core::ByteRgba::new(0x80, 0x80, 0xff, 0x40)
    );

    let untextured = RenderMaterial::from_nif(&Material::default());

    assert_eq!(
        untextured.missing_texture_color,
        openfnv_core::ByteRgba::new(0xff, 0xff, 0xff, 0xff)
    );
    assert!(!untextured.has_texture_path());

    let scene = crate::SceneMesh {
        vertices: Vec::new(),
        indices: Vec::new(),
        material: lit,
        texture: None,
        terrain: None,
    };
    let converted = scene.world_material(&[]);

    assert_eq!(
        converted.base().base_color,
        bevy::prelude::Color::srgba_u8(0x80, 0x80, 0xff, 0xff)
    );
}
