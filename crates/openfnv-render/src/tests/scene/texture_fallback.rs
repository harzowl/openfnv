//! Missing-texture fallback tests.

use super::super::*;

#[test]
fn missing_texture_fallback_uses_the_engine_default_maps() {
    let mut lit_shader = shader(1);
    lit_shader.texture_set = Some(0);

    let lit = RenderMaterial::from_nif(&Material {
        shader: Some(lit_shader.clone()),
        textures: Some(TextureSet {
            paths: vec!["textures\\missing.dds".to_string()],
        }),
        ..Material::default()
    });

    assert_eq!(
        lit.missing_texture_color,
        openfnv_core::ByteRgba::new(0x80, 0x80, 0xff, 0xff)
    );
    assert!(lit.has_texture_path());

    let mut gloss_shader = lit_shader;
    gloss_shader.shader_flags = 0x80;

    let gloss = RenderMaterial::from_nif(&Material {
        shader: Some(gloss_shader),
        textures: Some(TextureSet {
            paths: vec!["textures\\missing.dds".to_string()],
        }),
        ..Material::default()
    });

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
    let converted = crate::scene::assets::material_from_scene(&scene, &[]);

    assert_eq!(
        converted.base().base_color,
        bevy::prelude::Color::srgba_u8(0x80, 0x80, 0xff, 0xff)
    );
}

fn textured_mesh(name: &str, texture: &str, shader_flags: u32) -> Mesh {
    let mut shader = shader(1);
    shader.shader_flags = shader_flags;

    Mesh {
        name: Some(name.to_string()),
        world: openfnv_core::TransformMatrix::IDENTITY,
        geometry: geometry(),
        material: Material {
            shader: Some(shader),
            textures: Some(TextureSet {
                paths: vec![texture.to_string()],
            }),
            ..Material::default()
        },
        segments: Vec::new(),
        skin: None,
    }
}

/// Asserts the actor texture resolver result for one mesh and overrides.
fn assert_actor_texture(
    mesh: &Mesh,
    kind: openfnv_models::ActorPartKind,
    part: Option<&str>,
    eye: Option<&str>,
    expected: &str,
) {
    assert_eq!(
        crate::scene::assets::resolve_actor_texture_path(mesh, kind, part, eye),
        Some(expected)
    );
}

#[test]
fn actor_part_textures_follow_part_kind_and_overrides() {
    use openfnv_models::ActorPartKind;

    let head = textured_mesh("HeadMale", r"textures\characters\male\HeadHuman.dds", 0);
    let body = textured_mesh(
        "Arms:1",
        r"textures\characters\male\UpperBodyMale.dds",
        1 << 10,
    );
    let underwear = textured_mesh("Arms:0", r"textures\armor\underwear\UnderwearM.dds", 0);
    let eye = textured_mesh(
        "EyeLeftHuman:0",
        r"textures\characters\eyes\EyeDefault.dds",
        0,
    );
    let hair = textured_mesh("NoHat", r"textures\characters\hair\HairBase.dds", 0);
    assert_actor_texture(
        &head,
        ActorPartKind::Head,
        Some(r"Characters\Male\HeadHumanOld.dds"),
        None,
        r"Characters\Male\HeadHumanOld.dds",
    );
    assert_actor_texture(
        &body,
        ActorPartKind::Body,
        Some(r"Characters\Male\UpperBodyMale.dds"),
        None,
        r"Characters\Male\UpperBodyMale.dds",
    );
    assert_actor_texture(
        &underwear,
        ActorPartKind::Body,
        Some(r"Characters\Male\UpperBodyMale.dds"),
        None,
        r"textures\armor\underwear\UnderwearM.dds",
    );
    assert_actor_texture(
        &eye,
        ActorPartKind::Face,
        None,
        Some(r"Characters\Eyes\EyeBlue.dds"),
        r"Characters\Eyes\EyeBlue.dds",
    );
    assert_actor_texture(
        &eye,
        ActorPartKind::Face,
        None,
        None,
        r"textures\characters\eyes\EyeDefault.dds",
    );
    assert_actor_texture(
        &hair,
        ActorPartKind::Hair,
        Some(r"Characters\Hair\HairBalding.dds"),
        None,
        r"Characters\Hair\HairBalding.dds",
    );
}

#[test]
fn actor_body_skin_shapes_are_distinguished_from_underwear() {
    let body = textured_mesh("Arms:1", "", 1 << 10);
    let underwear = textured_mesh("Arms:0", "", 0);

    assert!(crate::scene::textures::is_skin_material(&body.material));
    assert!(!crate::scene::textures::is_skin_material(
        &underwear.material
    ));
}
