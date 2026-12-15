//! Render-state, transform and terrain tests.

mod moons;
mod retail;
mod sky;
mod sky_units;
mod transform;

use openfnv_formats_nif::{
    Alpha, GeometryData, Material, Mesh, NoLightingProperty, Shader, Stencil, TextureSet, ZBuffer,
};

use crate::{BlendFactor, BlendMode, Compare, CullMode, RenderMaterial, ShaderModel, Vertex};

#[test]
fn sun_billboard_system_initializes_without_query_conflicts() {
    use bevy::prelude::{App, Time, Update};

    let mut app = App::new();

    app.init_resource::<Time>();
    app.init_resource::<crate::SessionHost>();
    app.init_resource::<crate::sky_dome::SkyDomeState>();
    app.add_systems(Update, crate::celestial::update_sun_billboards);
    app.update();
}

fn geometry() -> GeometryData {
    GeometryData {
        positions: Vec::new(),
        normals: Vec::new(),
        tangents: Vec::new(),
        bitangents: Vec::new(),
        uvs: Vec::new(),
        colors: Vec::new(),
        indices: Vec::new(),
        bound_center: [0.0; 3],
        bound_radius: 0.0,
    }
}

fn mesh(material: Material, x: f32, name: &str) -> Mesh {
    Mesh {
        name: Some(name.to_string()),
        world: [
            [1.0, 0.0, 0.0, x],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
        geometry: geometry(),
        material,
    }
}

fn shader(shader_type: u32) -> Shader {
    Shader {
        property_flags: 0,
        shader_type,
        shader_flags: 0,
        shader_flags2: 0,
        environment_scale: 0.0,
        clamp_mode: 0,
        texture_set: None,
        refraction_strength: 0.0,
        refraction_fire_period: 0,
        parallax_max_passes: 0.0,
        parallax_scale: 0.0,
    }
}

fn no_lighting(shader_flags2: u32) -> NoLightingProperty {
    NoLightingProperty {
        property_flags: 0,
        shader_type: 33,
        shader_flags: 0,
        shader_flags2,
        environment_scale: 0.0,
        clamp_mode: 0,
        texture: None,
    }
}

fn alpha_material(flags: u16, threshold: u8) -> RenderMaterial {
    RenderMaterial::from_nif(&Material {
        alpha: Some(Alpha { flags, threshold }),
        ..Material::default()
    })
}

#[test]
fn selects_lit_and_unlit_models() {
    let lit = RenderMaterial::from_nif(&Material::default());
    let unlit = RenderMaterial::from_nif(&Material {
        shader: Some(shader(33)),
        ..Material::default()
    });

    assert_eq!(lit.state.shader, ShaderModel::Lit);
    assert_eq!(unlit.state.shader, ShaderModel::Unlit);

    let legacy = RenderMaterial::from_nif(&Material {
        no_lighting: Some(no_lighting(0)),
        ..Material::default()
    });

    assert_eq!(legacy.state.shader, ShaderModel::Unlit);
}

#[test]
fn maps_blend_and_alpha_test() {
    let flags = 0x0001 | (6 << 1) | (7 << 5) | 0x0200 | (3 << 10);
    let material = alpha_material(flags, 128);

    assert_eq!(
        material.state.blend,
        BlendMode::Blend {
            source: BlendFactor::SourceAlpha,
            destination: BlendFactor::InverseSourceAlpha,
        }
    );
    assert_eq!(
        material.state.alpha_test,
        Some(crate::AlphaTest {
            function: Compare::LessEqual,
            threshold: 128,
        })
    );
}

#[test]
fn reads_the_no_transparency_multisampling_flag() {
    let material = Material {
        no_lighting: Some(no_lighting(0x0040_0000)),
        ..Material::default()
    };
    let converted = RenderMaterial::from_nif(&material);

    assert!(converted.no_transparency_multisampling);
    assert!(!RenderMaterial::from_nif(&Material::default()).no_transparency_multisampling);
}

#[test]
fn blended_alpha_test_keeps_blending_and_its_cutoff() {
    use bevy::pbr::Material as _;
    use bevy::prelude::AlphaMode;

    let flags = 0x0001 | (6 << 1) | (7 << 5) | 0x0200 | (4 << 10);
    let material = alpha_material(flags, 128);

    assert_eq!(
        crate::scene_assets::alpha_mode(&material),
        AlphaMode::Mask(128.0 / 255.0)
    );

    let scene = crate::SceneMesh {
        vertices: Vec::new(),
        indices: Vec::new(),
        material,
        texture: None,
    };
    let mut converted = crate::scene_assets::material_from_scene(&scene, &[]);

    assert_eq!(converted.base().alpha_mode, AlphaMode::Mask(128.0 / 255.0));
    assert_eq!(converted.alpha_mode(), AlphaMode::Blend);
    assert_eq!(
        converted.coverage(),
        crate::world_material::CoverageMode::Off
    );

    converted.set_coverage_enabled(true);
    assert_eq!(converted.alpha_mode(), AlphaMode::Blend);
    assert_eq!(
        converted.coverage(),
        crate::world_material::CoverageMode::Alpha
    );
}

#[test]
fn transparency_multisampling_follows_the_retail_alpha_test() {
    let alpha = |function: u16| alpha_material(0x0200 | (function << 10), 128);

    assert_eq!(
        crate::scene_assets::coverage_mode(&alpha(4)),
        crate::world_material::CoverageMode::Alpha
    );
    assert_eq!(
        crate::scene_assets::coverage_mode(&alpha(6)),
        crate::world_material::CoverageMode::Alpha
    );
    assert_eq!(
        crate::scene_assets::coverage_mode(&alpha(3)),
        crate::world_material::CoverageMode::Discard
    );

    let flagged = RenderMaterial::from_nif(&Material {
        alpha: Some(Alpha {
            flags: 0x0200 | (4 << 10),
            threshold: 128,
        }),
        no_lighting: Some(no_lighting(0x0040_0000)),
        ..Material::default()
    });
    assert_eq!(
        crate::scene_assets::coverage_mode(&flagged),
        crate::world_material::CoverageMode::Off
    );
}

#[test]
fn coverage_material_uses_bevy_alpha_to_coverage_pipeline() {
    use bevy::pbr::Material as _;
    use bevy::prelude::AlphaMode;

    let material = |function: u16| {
        let scene = crate::SceneMesh {
            vertices: Vec::new(),
            indices: Vec::new(),
            material: alpha_material(0x0200 | (function << 10), 128),
            texture: None,
        };

        crate::scene_assets::material_from_scene(&scene, &[])
    };
    let mut pass = material(4);
    let mut fail = material(3);

    assert_eq!(pass.coverage(), crate::world_material::CoverageMode::Off);
    assert_eq!(pass.base().alpha_mode, AlphaMode::Mask(128.0 / 255.0));
    pass.set_coverage_enabled(true);
    fail.set_coverage_enabled(true);
    assert_eq!(pass.coverage(), crate::world_material::CoverageMode::Alpha);
    assert_eq!(
        fail.coverage(),
        crate::world_material::CoverageMode::Discard
    );
    assert_eq!(pass.base().alpha_mode, AlphaMode::Mask(128.0 / 255.0));
    assert_eq!(fail.base().alpha_mode, AlphaMode::Mask(128.0 / 255.0));
    assert_eq!(pass.alpha_mode(), AlphaMode::AlphaToCoverage);
    assert_eq!(fail.alpha_mode(), AlphaMode::AlphaToCoverage);
    fail.set_coverage_enabled(false);
    assert_eq!(fail.base().alpha_mode, AlphaMode::Mask(128.0 / 255.0));
    assert_eq!(fail.alpha_mode(), AlphaMode::Mask(128.0 / 255.0));
}

#[test]
fn maps_depth_and_cull() {
    let material = RenderMaterial::from_nif(&Material {
        zbuffer: Some(ZBuffer {
            flags: 0x0001 | 0x0002 | (4 << 2),
        }),
        stencil: Some(Stencil {
            flags: 0x0001 | (3 << 10),
            reference: 0,
            mask: 0,
        }),
        ..Material::default()
    });

    assert_eq!(material.state.depth.function, Compare::Greater);
    assert!(material.state.depth.test);
    assert!(material.state.depth.write);
    assert_eq!(material.state.cull, CullMode::None);
}

#[test]
fn carries_texture_paths() {
    let material = RenderMaterial::from_nif(&Material {
        textures: Some(TextureSet {
            paths: vec!["textures\\diffuse.dds".to_string()],
        }),
        ..Material::default()
    });

    assert_eq!(material.textures, ["textures\\diffuse.dds"]);
}

fn triangle_mesh(material: Material, x: f32) -> Mesh {
    let mut mesh = mesh(material, x, "triangle");

    mesh.geometry = GeometryData {
        positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        normals: vec![[0.0, 0.0, 1.0]; 3],
        uvs: vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
        indices: vec![0, 1, 2],
        ..geometry()
    };
    mesh
}

#[test]
fn applies_the_world_transform_to_vertices() {
    let mesh = triangle_mesh(Material::default(), 4.0);
    let vertices = Vertex::from_mesh(&mesh);

    assert_eq!(vertices.len(), 3);
    assert_eq!(vertices[0].position, [4.0, 0.0, 0.0]);
    assert_eq!(vertices[1].position, [5.0, 0.0, 0.0]);
    assert_eq!(vertices[2].normal, [0.0, 0.0, 1.0]);
    assert_eq!(vertices[0].color, [1.0; 4]);
}

fn terrain_landscape() -> openfnv_data::Landscape {
    let mut heights = Vec::new();
    heights.extend_from_slice(&100.0f32.to_le_bytes());
    heights.extend_from_slice(&[0u8; 1089]);
    heights.extend_from_slice(&[0, 0, 0]);

    let base = [0x21u8, 0x43, 0, 0, 2, 9, 0xff, 0xff];

    openfnv_data::Landscape::decode([
        (
            openfnv_formats_esm::Signature::new(*b"VHGT"),
            heights.as_slice(),
        ),
        (
            openfnv_formats_esm::Signature::new(*b"VCLR"),
            vec![0u8; 3267].as_slice(),
        ),
        (
            openfnv_formats_esm::Signature::new(*b"BTXT"),
            base.as_slice(),
        ),
    ])
    .expect("landscape")
}

#[test]
fn builds_four_terrain_quadrants() {
    let landscape = terrain_landscape();
    let meshes = crate::terrain_meshes(&landscape, 2, 3);

    assert_eq!(meshes.len(), 4);
    assert_eq!(meshes[0].quadrant, openfnv_data::Quadrant::BottomLeft);
    assert_eq!(meshes[3].quadrant, openfnv_data::Quadrant::TopRight);

    for mesh in &meshes {
        assert_eq!(mesh.vertices.len(), 289);
        assert_eq!(mesh.indices.len(), 1536);
    }

    assert_eq!(
        meshes[0].vertices[0].position,
        [2.0 * 4096.0, 3.0 * 4096.0, 800.0]
    );
    assert_eq!(
        meshes[0].vertices[288].position,
        [2.0 * 4096.0 + 2048.0, 3.0 * 4096.0 + 2048.0, 800.0]
    );
    assert_eq!(
        meshes[3].vertices[0].position,
        [2.0 * 4096.0 + 2048.0, 3.0 * 4096.0 + 2048.0, 800.0]
    );
    assert_eq!(meshes[2].base_texture.map(|id| id.raw()), Some(0x4321));
    assert_eq!(meshes[0].vertices[0].uv, [0.0, 0.0]);
    assert_eq!(meshes[0].vertices[16].uv, [8.0, 0.0]);
    assert_eq!(meshes[3].vertices[0].uv, [8.0, 8.0]);
    assert_eq!(meshes[0].vertices[0].color, [0.0, 0.0, 0.0, 1.0]);
    assert_eq!(&meshes[0].indices[..6], &[0, 1, 17, 1, 18, 17]);
}

#[test]
fn terrain_triangles_face_up() {
    let landscape = terrain_landscape();
    let mesh = &crate::terrain_meshes(&landscape, 0, 0)[0];
    let first = mesh.vertices[0].position;
    let second = mesh.vertices[1].position;
    let third = mesh.vertices[17].position;
    let edge_a = [
        second[0] - first[0],
        second[1] - first[1],
        second[2] - first[2],
    ];
    let edge_b = [
        third[0] - first[0],
        third[1] - first[1],
        third[2] - first[2],
    ];
    let normal_z = edge_a[0] * edge_b[1] - edge_a[1] * edge_b[0];

    assert!(normal_z > 0.0);
}

#[test]
fn a_landscape_without_heights_has_no_meshes() {
    assert!(crate::terrain_meshes(&openfnv_data::Landscape::default(), 0, 0).is_empty());
}

#[test]
fn image_space_tint_decodes_to_linear_working_space() {
    let look = crate::image_space::ImageSpaceLook {
        tint: [0.215_686_28, 0.466_666_67, 0.925_490_2, 0.627_451],
        fade: [1.0, 1.0, 1.0, 0.0],
    };
    let uniform = crate::image_space_post::ImageSpaceUniform::from_look(look);

    assert!(
        (uniform.tint.x - 0.038_204_42).abs() < 1e-5,
        "{:?}",
        uniform.tint
    );
    assert!((uniform.tint.y - 0.184_475).abs() < 1e-5);
    assert!((uniform.tint.z - 0.838_8).abs() < 1e-4);
    assert!((uniform.tint.w - 0.627_451).abs() < 1e-6);
}

#[test]
fn lighting_colours_stay_normalized_weather_multipliers() {
    let light = crate::render::linear_color([0.5, 1.0, 0.25]);
    let linear = light.to_linear();
    let display = bevy::color::Color::srgb(0.5, 1.0, 0.25).to_linear();

    assert!((linear.red - 0.5).abs() < 1e-6);
    assert!((linear.green - 1.0).abs() < 1e-6);
    assert!((linear.blue - 0.25).abs() < 1e-6);
    assert!((linear.red - display.red).abs() > 0.1);
}

#[test]
fn normalized_lighting_compensates_bevy_pbr_factors() {
    use bevy::camera::Exposure;

    let exposure = Exposure::default().exposure();
    let ambient = crate::render::ambient_brightness(exposure);
    let sun = crate::render::sun_illuminance(exposure);

    assert!(
        (ambient * exposure * 0.4524 - 1.0).abs() < 0.01,
        "{ambient}"
    );
    assert!(
        (sun * exposure / core::f32::consts::PI - 1.0).abs() < 0.01,
        "{sun}"
    );
}

#[test]
fn distance_fog_follows_interior_lighting() {
    use bevy::pbr::FogFalloff;

    let lighting = crate::interior::saloon_lighting();
    let interior = crate::interior::InteriorFog::from_lighting(Some(lighting));
    let mut fog = crate::render::exterior_fog();

    crate::render::apply_distance_fog(&mut fog, Some(interior.into()));

    match fog.falloff {
        FogFalloff::Linear { start, end } => {
            assert_eq!((start, end), (64.0, 3750.0));
        }
        _ => panic!("interior fog is not linear"),
    }

    assert_eq!(fog.directional_light_exponent, 1.25);
    assert_eq!(fog.color.to_linear().alpha, 0.0);
    assert!(fog.color.to_linear().blue > fog.color.to_linear().red);
    assert_eq!(fog.directional_light_color.to_linear().alpha, 1.0);

    crate::render::apply_distance_fog(&mut fog, None);

    assert_eq!(fog.color, bevy::color::Color::NONE);
    assert_eq!(fog.directional_light_color, bevy::color::Color::NONE);
}
