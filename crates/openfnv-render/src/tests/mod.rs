//! Render-state, transform and terrain tests.

mod image_space;
mod precipitation;
pub(crate) mod retail;
mod scene;
mod sky;
mod terrain;

use openfnv_core::{
    Direction, Position, Rgb, Rgba, TextureCoordinate, TransformMatrix, TransformRow,
};
use openfnv_formats_nif::{
    Alpha, GeometryData, Material, Mesh, NoLightingProperty, Shader, Stencil, SurfaceState,
    TextureSet, ZBuffer,
};

use crate::{
    AlphaThreshold, BlendFactor, BlendMode, Compare, CullMode, RenderMaterial, ShaderModel, Vertex,
};

pub(crate) fn geometry() -> GeometryData {
    GeometryData {
        positions: Vec::new(),
        normals: Vec::new(),
        tangents: Vec::new(),
        bitangents: Vec::new(),
        uvs: Vec::new(),
        colors: Vec::new(),
        indices: Vec::new(),
        bounds: openfnv_formats_nif::BoundingSphere {
            center: Position::ZERO,
            radius: openfnv_formats_nif::Radius::ZERO,
        },
        additional_data: None,
    }
}

fn mesh(material: Material, x: f32, name: &str) -> Mesh {
    Mesh {
        name: Some(name.to_string()),
        world: TransformMatrix::from_rows(
            TransformRow::x_row(1.0, x),
            TransformRow::y_row(1.0, 0.0),
            TransformRow::z_row(1.0, 0.0),
        ),
        geometry: geometry(),
        material,
        segments: Vec::new(),
        skin: None,
    }
}

fn shader(shader_type: u32) -> Shader {
    Shader {
        property_flags: 0,
        kind: shader_type,
        flags: 0,
        second_shader_flags: 0,
        environment_scale: 0.0,
        clamp_mode: 0,
        texture_set: None,
        refraction_strength: 0.0,
        refraction_fire_period: 0,
        parallax_max_passes: 0.0,
        parallax_scale: 0.0,
    }
}

fn no_lighting(second_shader_flags: u32) -> NoLightingProperty {
    NoLightingProperty {
        property_flags: 0,
        shader_type: 33,
        shader_flags: 0,
        second_shader_flags,
        environment_scale: 0.0,
        clamp_mode: 0,
        texture: None,
    }
}

fn alpha_material(flags: u16, threshold: u8) -> RenderMaterial {
    RenderMaterial::from_nif(&Material {
        surface: SurfaceState {
            alpha: Some(Alpha { flags, threshold }),
            ..SurfaceState::default()
        },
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
            threshold: AlphaThreshold::new(128),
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

    assert!(converted.multisampling.is_disabled());
    assert!(
        !RenderMaterial::from_nif(&Material::default())
            .multisampling
            .is_disabled()
    );
}

#[test]
fn blended_alpha_test_keeps_blending_and_its_cutoff() {
    use bevy::pbr::Material as _;
    use bevy::prelude::AlphaMode;

    let flags = 0x0001 | (6 << 1) | (7 << 5) | 0x0200 | (4 << 10);
    let material = alpha_material(flags, 128);

    assert_eq!(material.alpha_mode(), AlphaMode::Mask(128.0 / 255.0));

    let scene = crate::SceneMesh {
        vertices: Vec::new(),
        indices: Vec::new(),
        material,
        texture: None,
        terrain: None,
    };
    let mut converted = scene.world_material(&[]);

    assert_eq!(converted.base().alpha_mode, AlphaMode::Mask(128.0 / 255.0));
    assert_eq!(converted.alpha_mode(), AlphaMode::Blend);
    assert_eq!(
        converted.coverage(),
        crate::material::world::CoverageMode::Off
    );

    converted.set_coverage_enabled(true);
    assert_eq!(converted.alpha_mode(), AlphaMode::Blend);
    assert_eq!(
        converted.coverage(),
        crate::material::world::CoverageMode::Alpha
    );
}

#[test]
fn transparency_multisampling_follows_the_retail_alpha_test() {
    let alpha = |function: u16| alpha_material(0x0200 | (function << 10), 128);

    assert_eq!(
        alpha(4).coverage_mode(),
        crate::material::world::CoverageMode::Alpha
    );
    assert_eq!(
        alpha(6).coverage_mode(),
        crate::material::world::CoverageMode::Alpha
    );
    assert_eq!(
        alpha(3).coverage_mode(),
        crate::material::world::CoverageMode::Discard
    );

    let flagged = RenderMaterial::from_nif(&Material {
        surface: SurfaceState {
            alpha: Some(Alpha {
                flags: 0x0200 | (4 << 10),
                threshold: 128,
            }),
            ..SurfaceState::default()
        },
        no_lighting: Some(no_lighting(0x0040_0000)),
        ..Material::default()
    });
    assert_eq!(
        flagged.coverage_mode(),
        crate::material::world::CoverageMode::Off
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
            terrain: None,
        };

        scene.world_material(&[])
    };
    let mut pass = material(4);
    let mut fail = material(3);

    assert_eq!(pass.coverage(), crate::material::world::CoverageMode::Off);
    assert_eq!(pass.base().alpha_mode, AlphaMode::Mask(128.0 / 255.0));
    pass.set_coverage_enabled(true);
    fail.set_coverage_enabled(true);
    assert_eq!(pass.coverage(), crate::material::world::CoverageMode::Alpha);
    assert_eq!(
        fail.coverage(),
        crate::material::world::CoverageMode::Discard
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
        surface: SurfaceState {
            zbuffer: Some(ZBuffer {
                flags: 0x0001 | 0x0002 | (4 << 2),
            }),
            stencil: Some(Stencil {
                flags: 0x0001 | (3 << 10),
                reference: 0,
                mask: 0,
            }),
            ..SurfaceState::default()
        },
        ..Material::default()
    });

    assert_eq!(material.state.depth.function, Compare::Greater);
    assert!(material.state.depth.writes.test);
    assert!(material.state.depth.writes.write);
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
        positions: vec![
            Position::from_xz(0.0, 0.0),
            Position::from_xz(1.0, 0.0),
            Position::from_xy(0.0, 1.0),
        ],
        normals: vec![Direction::z_axis(); 3],
        uvs: vec![
            TextureCoordinate::new(0.0, 0.0),
            TextureCoordinate::new(1.0, 0.0),
            TextureCoordinate::new(0.0, 1.0),
        ],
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
    assert_eq!(vertices[0].position, Position::from_xz(4.0, 0.0));
    assert_eq!(vertices[1].position, Position::from_xz(5.0, 0.0));
    assert_eq!(vertices[2].normal, Direction::z_axis());
    assert_eq!(vertices[0].color, Rgba::opaque_white());
}

#[test]
fn lighting_colours_stay_normalized_weather_multipliers() {
    let light = crate::render::linear_color(Rgb::new(0.5, 1.0, 0.25));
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

    let lighting = crate::sky::atmosphere::interior::saloon_lighting();
    let interior = crate::sky::atmosphere::interior::InteriorFog::from_lighting(Some(lighting));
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

#[test]
fn vertical_fov_uses_the_retail_four_three_tangent_ratio() {
    let vertical_degrees = crate::camera::vertical_fov_radians(75.0).to_degrees();
    let expected = 2.0
        * ((75.0f32.to_radians() * 0.5).tan() * 0.75)
            .atan()
            .to_degrees();

    assert!(
        (vertical_degrees - expected).abs() < 1e-4,
        "{vertical_degrees}"
    );
    assert!((vertical_degrees - 59.85).abs() < 0.1, "{vertical_degrees}");
}

#[test]
fn projection_far_stays_beyond_the_sky_dome() {
    let sky_far = crate::sky::dome::SKY_RADIUS * 2.0;

    assert_eq!(crate::camera::projection_far(10_240.0), sky_far);
    assert_eq!(crate::camera::projection_far(300_000.0), 300_000.0);
}

#[test]
fn camera_axes_groups_right_up_and_forward() {
    let basis = crate::render::camera_axes(bevy::math::Quat::IDENTITY);

    assert_eq!(basis.right, Direction::from_xy(1.0, 0.0));
    assert_eq!(basis.up, Direction::z_axis());
    assert_eq!(basis.forward, Direction::y_axis());
}
