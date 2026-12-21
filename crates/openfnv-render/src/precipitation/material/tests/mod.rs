use openfnv_core::{Acceleration, Basis, Direction, Offset, RotationMatrix, RotationRow};
use openfnv_formats_nif::{
    BoxDimensions, EmitterEmission, EmitterParameters, PrecipitationBillboard,
    PrecipitationEmitter, PrecipitationSystem, PrecipitationTemplate, PrecipitationTransform,
    PrecipitationVolume, SystemDynamics,
};

use bevy::render::render_resource::RenderPipelineDescriptor;
use bevy::shader::ShaderDefVal;

use super::*;
use crate::precipitation::geometry::build_geometry;

fn parameters() -> EmitterParameters {
    EmitterParameters {
        speed: 1.0,
        speed_variation: 0.0,
        declination: 0.0,
        declination_variation: 0.0,
        planar_angle: 0.0,
        planar_angle_variation: 0.0,
        initial_radius: 2.0,
        initial_radius_variation: 0.0,
        life_span: 1.0,
        life_span_variation: 0.0,
    }
}

fn unit_volume() -> PrecipitationVolume {
    PrecipitationVolume::Box {
        transform: PrecipitationTransform::IDENTITY,
        size: BoxDimensions {
            width: 2.0,
            height: 2.0,
            depth: 2.0,
        },
    }
}

fn system(billboard: PrecipitationBillboard) -> PrecipitationSystem {
    PrecipitationSystem {
        billboard,
        texture: None,
        emitter: PrecipitationEmitter {
            parameters: parameters(),
            emission: EmitterEmission::new(4.0),
            volume: unit_volume(),
        },
        dynamics: SystemDynamics {
            rotation_speed: 0.75,
            world_space: false,
        },
        gravity: Acceleration::ZERO,
        grow_fade: None,
        placement: PrecipitationTransform::IDENTITY,
        template: PrecipitationTemplate::Quad,
    }
}

fn geometry(billboard: PrecipitationBillboard) -> PrecipitationGeometry {
    build_geometry(&system(billboard), 7).expect("geometry")
}

fn assert_camera_basis(
    material: &mut PrecipitationMaterial,
    right: Direction,
    up: Direction,
    expected_right: Vec4,
    expected_up: Vec4,
) {
    material.set_camera_basis(Basis::new(right, up, Direction::y_axis()));

    assert_eq!(material.uniform().view.cam_right, expected_right);
    assert_eq!(material.uniform().view.cam_up, expected_up);
}

fn assert_default_system_uniform(material: &PrecipitationMaterial) {
    let system = &material.uniform().system;

    assert_eq!(system.velocity, crate::math::vec4_z_axis());
    assert_eq!(system.bounds_min, Vec4::new(-1.0, -1.0, 0.0, 0.0));
    assert_eq!(system.bounds_max, Vec4::new(1.0, 1.0, 1.0, 0.0));
    assert_eq!(system.eye, Vec4::new(0.0, 0.0, 0.0, 1.0));
    assert_eq!(system.params, Vec4::new(0.0, 1.0, 0.75, 0.0));
}

fn assert_default_view_uniform(material: &PrecipitationMaterial) {
    let view = &material.uniform().view;

    assert_eq!(view.ambient, Vec4::new(1.0, 1.0, 1.0, 1.0));
}

fn assert_default_spawn_uniform(material: &PrecipitationMaterial) {
    let spawn = &material.uniform().spawn;

    assert_eq!(spawn.counts.x, 4.0);
    assert_eq!(spawn.gravity, Vec4::new(0.0, 0.0, 0.0, 0.0));
    assert_eq!(spawn.spawn_origin, Vec4::new(0.0, 0.0, 0.0, 1.0));
    assert_eq!(spawn.spawn_x, Vec4::new(2.0, 0.0, 0.0, 0.0));
    assert_eq!(spawn.spawn_y, Vec4::new(0.0, 2.0, 0.0, 0.0));
    assert_eq!(spawn.spawn_extent, Vec4::new(0.0, 0.0, 2.0, 0.0));
    assert_eq!(spawn.grow_fade, crate::math::vec4_z_axis());
}

fn default_material() -> PrecipitationMaterial {
    let geometry = geometry(PrecipitationBillboard::CameraFacing);
    let material = PrecipitationMaterial::new(&geometry, None, true);

    assert_default_system_uniform(&material);
    assert_default_view_uniform(&material);
    assert_default_spawn_uniform(&material);

    material
}

#[test]
fn sets_geometry_uniforms_and_animation_controls() {
    let mut material = default_material();

    material.set_time(12.5);
    material.set_frame_seconds(0.016);
    material.set_active_particles(2);
    assert_eq!(material.uniform().system.params.x, 12.5);
    assert_eq!(material.uniform().system.params.w, 0.016);
    assert_eq!(material.uniform().spawn.counts.x, 2.0);
    material.set_frame_seconds(1.0);
    assert_eq!(material.uniform().system.params.w, 0.166);
    assert_camera_basis(
        &mut material,
        Direction::from_xy(1.0, 0.0),
        Direction::new(0.0, 0.5, 0.5),
        Vec4::new(1.0, 0.0, 0.0, 0.0),
        Vec4::new(0.0, 0.5, 0.5, 0.0),
    );
}

fn gravity_placement_system() -> PrecipitationSystem {
    let mut system = system(PrecipitationBillboard::CameraUp);
    system.gravity = Acceleration::new(0.0, 0.0, -8640.0);
    system.grow_fade = Some(openfnv_formats_nif::PrecipitationGrowFade {
        grow_time: 0.25,
        fade_time: 0.5,
        base_scale: 0.0,
    });
    system.placement = PrecipitationTransform {
        translation: Offset::new(0.0, 0.0, 1024.0),
        ..PrecipitationTransform::IDENTITY
    };

    if let PrecipitationVolume::Box { transform, .. } = &mut system.emitter.volume {
        transform.translation = Offset::new(5.0, 0.0, 0.0);
    }

    system
}

#[test]
fn maps_gravity_and_placement_into_system_space() {
    let system = gravity_placement_system();
    let geometry = build_geometry(&system, 7).expect("geometry");
    let mut material = PrecipitationMaterial::new(&geometry, None, false);

    assert_eq!(
        material.uniform().system.eye,
        Vec4::new(0.0, 0.0, -1024.0, 1.0)
    );
    assert_eq!(
        material.uniform().spawn.gravity,
        Vec4::new(0.0, 0.0, -8640.0, 0.0)
    );
    assert_eq!(
        material.uniform().spawn.grow_fade,
        Vec4::new(0.25, 0.5, 0.0, 0.0)
    );
    assert_eq!(material.uniform().view.ambient, Vec4::ZERO);
    assert_eq!(
        PrecipitationMaterialKey::from(&material),
        PrecipitationMaterialKey {
            face: false,
            screen: true,
            standard: true,
            snow: false,
        }
    );
    assert_eq!(
        material.uniform().spawn.spawn_origin,
        Vec4::new(5.0, 0.0, 0.0, 1.0)
    );
    assert_camera_basis(
        &mut material,
        Direction::from_xy(1.0, 0.0),
        Direction::z_axis(),
        Vec4::new(1.0, 0.0, 0.0, 0.0),
        crate::math::vec4_z_axis(),
    );
}

#[test]
fn rotates_camera_basis_by_placement() {
    let mut system = system(PrecipitationBillboard::CameraUp);
    system.placement = PrecipitationTransform {
        rotation: RotationMatrix::new(
            RotationRow::new(0.0, 1.0, 0.0),
            RotationRow::new(-1.0, 0.0, 0.0),
            RotationRow::new(0.0, 0.0, 1.0),
        ),
        ..PrecipitationTransform::IDENTITY
    };

    let geometry = build_geometry(&system, 7).expect("geometry");
    let mut material = PrecipitationMaterial::new(&geometry, None, false);

    assert_camera_basis(
        &mut material,
        Direction::from_xy(1.0, 0.0),
        Direction::z_axis(),
        Vec4::new(0.0, 1.0, 0.0, 0.0),
        crate::math::vec4_z_axis(),
    );
}

#[test]
fn selects_the_retail_blend_and_shader_variant() {
    use bevy::pbr::Material as _;

    let facing =
        PrecipitationMaterial::new(&geometry(PrecipitationBillboard::CameraFacing), None, false);
    let snow = PrecipitationMaterial::new(&geometry(PrecipitationBillboard::CameraUp), None, true);

    assert_eq!(facing.alpha_mode(), AlphaMode::Blend);
    assert!(!PrecipitationMaterial::enable_prepass());
    assert!(!PrecipitationMaterial::enable_shadows());
    assert!(!PrecipitationMaterial::enable_oit());
    assert_eq!(
        facing.bind_group_data(),
        PrecipitationMaterialKey {
            face: true,
            screen: false,
            standard: false,
            snow: false,
        }
    );
    assert_eq!(
        snow.bind_group_data(),
        PrecipitationMaterialKey {
            face: false,
            screen: false,
            standard: false,
            snow: true,
        }
    );
    assert_eq!(precipitation_depth_compare(), CompareFunction::GreaterEqual);
    assert_eq!(
        precipitation_write_mask(),
        ColorWrites::RED | ColorWrites::GREEN | ColorWrites::BLUE
    );
}

fn shader_descriptor() -> RenderPipelineDescriptor {
    use bevy::render::render_resource::{
        ColorTargetState, DepthBiasState, DepthStencilState, FragmentState, StencilState,
        TextureFormat,
    };

    RenderPipelineDescriptor {
        fragment: Some(FragmentState {
            targets: vec![Some(ColorTargetState::from(TextureFormat::Rgba8Unorm))],
            ..FragmentState::default()
        }),
        depth_stencil: Some(DepthStencilState {
            format: TextureFormat::Depth32Float,
            depth_write_enabled: None,
            depth_compare: None,
            stencil: StencilState::default(),
            bias: DepthBiasState::default(),
        }),
        ..RenderPipelineDescriptor::default()
    }
}

fn assert_pipeline_state(descriptor: &RenderPipelineDescriptor, expected: &[ShaderDefVal]) {
    assert_eq!(descriptor.vertex.shader_defs, expected);
    assert_eq!(
        &descriptor.fragment.as_ref().expect("fragment").shader_defs,
        expected
    );
    assert_eq!(descriptor.primitive.cull_mode, None);
    assert!(!descriptor.multisample.alpha_to_coverage_enabled);

    let Some(Some(target)) = descriptor
        .fragment
        .as_ref()
        .and_then(|fragment| fragment.targets.first())
    else {
        panic!("target");
    };
    let depth = descriptor.depth_stencil.as_ref().expect("depth");
    assert_eq!(
        target.write_mask,
        ColorWrites::RED | ColorWrites::GREEN | ColorWrites::BLUE
    );
    assert_eq!(depth.depth_write_enabled, Some(false));
    assert_eq!(depth.depth_compare, Some(CompareFunction::GreaterEqual));
    assert_eq!(depth.bias.constant, 0);
    assert_eq!(depth.bias.slope_scale, 0.0);
    assert_eq!(depth.bias.clamp, 0.0);
}

#[test]
fn applies_shader_variant_and_pipeline_state() {
    let mut descriptor = shader_descriptor();
    apply_precipitation_state(
        &mut descriptor,
        PrecipitationMaterialKey {
            face: false,
            screen: false,
            standard: false,
            snow: true,
        },
    );

    let expected = [
        ShaderDefVal::Bool("PRECIP_BILLBOARD_UP".into(), true),
        ShaderDefVal::Bool("PRECIP_SNOW".into(), true),
    ];
    assert_pipeline_state(&descriptor, &expected);
}

#[test]
fn selects_the_screen_billboard_variant_for_gravity() {
    let mut descriptor = shader_descriptor();
    apply_precipitation_state(
        &mut descriptor,
        PrecipitationMaterialKey {
            face: false,
            screen: true,
            standard: true,
            snow: false,
        },
    );

    assert_eq!(
        descriptor.vertex.shader_defs,
        [
            ShaderDefVal::Bool("PRECIP_BILLBOARD_SCREEN".into(), true),
            ShaderDefVal::Bool("PRECIP_STANDARD".into(), true),
        ]
    );
}

#[test]
fn standard_particles_apply_the_retail_distance_fog_formula() {
    let source = include_str!("../../precipitation.wesl");
    assert!(source.contains("PRECIP_STANDARD"));
    assert!(source.contains("view_bindings::fog"));
    assert!(source.contains("apply_distance_fog"));
}
