//! Precipitation geometry, material, visibility and retail-model tests.

use bevy::mesh::{Mesh, VertexAttributeValues};
use openfnv_core::{
    Acceleration, Extents, Offset, Position, RotationMatrix, RotationRow, TextureCoordinate,
};
use openfnv_formats_nif::{
    CylinderDimensions, MeshEmission, PrecipitationSystem, PrecipitationTemplate,
    PrecipitationTransform, PrecipitationVolume, Radius,
};

mod support;

use self::support::*;

pub(crate) use self::support::{approx, build_system, decode};

/// Asserts one quad particle's seed, index and four corner positions and UVs.
fn assert_quad_particle(
    geometry: &crate::precipitation::geometry::PrecipitationGeometry,
    particle: usize,
) {
    let base = particle * 4;
    let seed = geometry.vertices[base].seed;

    assert_eq!(
        usize::from(geometry.vertices[base].particle_seed.particle()),
        particle
    );
    assert!(seed.x.abs() <= 4.0);
    assert!(seed.y.abs() <= 3.0);
    assert!((seed.z - 100.0).abs() <= 4.0);

    for (offset, (position, uv)) in [
        (
            Position::from_xz(-1.5, -1.5),
            TextureCoordinate::new(0.0, 1.0),
        ),
        (
            Position::from_xz(1.5, -1.5),
            TextureCoordinate::new(1.0, 1.0),
        ),
        (
            Position::from_xz(1.5, 1.5),
            TextureCoordinate::new(1.0, 0.0),
        ),
        (
            Position::from_xz(-1.5, 1.5),
            TextureCoordinate::new(0.0, 0.0),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let vertex = geometry.vertices[base + offset];
        assert_eq!(vertex.position, position);
        assert_eq!(vertex.uv, uv);
        assert_eq!(vertex.seed, seed);
    }
}

#[test]
fn builds_quad_templates_and_particle_seeds() {
    let mut system = system(
        PrecipitationTemplate::Quad,
        box_volume(Offset::new(0.0, 0.0, 100.0), Extents::new(8.0, 6.0, 4.0)),
    );
    system.emitter.parameters.initial_radius = 1.5;
    system.emitter.parameters.speed = 4.0;
    system.emitter.emission.birth_rate = 2.0;
    system.emitter.parameters.life_span = 1.0;

    let geometry = build_system(&system);

    assert_eq!(geometry.particle_count.value(), 2);
    assert_eq!(geometry.vertices.len(), 8);
    assert_eq!(geometry.indices, [0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]);
    approx_vec(geometry.motion.velocity, [0.0, 0.0, 4.0]);
    approx_vec(geometry.bounds.min, [-4.0, -3.0, 100.0]);
    approx_vec(geometry.bounds.max, [4.0, 3.0, 104.0]);

    for particle in 0..2 {
        assert_quad_particle(&geometry, particle);
    }
}

#[test]
fn keeps_gravity_grow_fade_and_placement_for_falling_motion() {
    let mut system = system(
        PrecipitationTemplate::Quad,
        box_volume(Offset::new(0.0, 0.0, 0.0), Extents::new(8.0, 6.0, 4.0)),
    );
    system.gravity = Acceleration::new(0.0, 0.0, -8640.0);
    system.emitter.parameters.life_span = 0.5;
    system.emitter.emission.birth_rate = 4.0;
    system.grow_fade = Some(openfnv_formats_nif::PrecipitationGrowFade {
        grow_time: 0.125,
        fade_time: 0.25,
        base_scale: 0.5,
    });
    system.placement = PrecipitationTransform {
        translation: Offset::new(0.0, 0.0, 1024.0),
        ..PrecipitationTransform::IDENTITY
    };

    let geometry = build_system(&system);

    assert_eq!(
        geometry.motion.gravity,
        Acceleration::new(0.0, 0.0, -8640.0)
    );
    assert!(geometry.spawn.is_box());
    assert_eq!(geometry.spawn.x(), Offset::new(8.0, 0.0, 0.0));
    assert_eq!(geometry.spawn.y(), Offset::new(0.0, 6.0, 0.0));
    assert_eq!(geometry.spawn.z(), Offset::new(0.0, 0.0, 4.0));
    approx(geometry.motion.timing.life_span, 0.5);
    assert_eq!(geometry.grow_fade, system.grow_fade);
    assert_eq!(geometry.placement, system.placement);
    assert_eq!(geometry.vertices.len(), 8);
    assert!(
        geometry.vertices[0].particle_seed.phase() >= 0.0
            && geometry.vertices[0].particle_seed.phase() <= 1.0
    );
    assert_eq!(
        geometry.vertices[0].particle_seed.phase(),
        geometry.vertices[3].particle_seed.phase()
    );
}

#[test]
fn rotates_velocity_and_applies_emitter_translation() {
    let first = RotationRow::new(0.0, 1.0, 0.0);
    let second = RotationRow::new(-1.0, 0.0, 0.0);
    let third = RotationRow::new(0.0, 0.0, 1.0);
    let rotation = RotationMatrix::new(first, second, third);
    let mut volume = box_volume(Offset::new(5.0, 6.0, 7.0), Extents::new(2.0, 2.0, 2.0));

    if let PrecipitationVolume::Box { transform, .. } = &mut volume {
        transform.rotation = rotation;
    }

    let mut system = system(PrecipitationTemplate::Quad, volume);
    system.emitter.parameters.speed = 2.0;
    system.emitter.emission.birth_rate = 2.0;

    let geometry = build_system(&system);

    approx_vec(geometry.motion.velocity, [0.0, 0.0, 2.0]);
    approx_vec(geometry.bounds.min, [-1.0, -1.0, 7.0]);
    approx_vec(geometry.bounds.max, [1.0, 1.0, 9.0]);
    approx_vec(geometry.spawn.origin(), [5.0, 6.0, 7.0]);
    approx_vec(geometry.spawn.x(), [0.0, -2.0, 0.0]);
    approx_vec(geometry.spawn.y(), [2.0, 0.0, 0.0]);
    approx_vec(geometry.spawn.z(), [0.0, 0.0, 2.0]);

    for particle in 0..2 {
        let seed = geometry.vertices[particle * 4].seed;
        assert!(seed.x >= 4.0 && seed.x <= 6.0, "{seed:?}");
        assert!(seed.y >= 5.0 && seed.y <= 7.0, "{seed:?}");
        assert!(seed.z >= 7.0 && seed.z <= 9.0, "{seed:?}");
    }
}

#[test]
fn samples_sphere_and_cylinder_volumes() {
    let sphere = PrecipitationVolume::Sphere {
        transform: PrecipitationTransform {
            translation: Offset::new(10.0, 0.0, 0.0),
            ..PrecipitationTransform::IDENTITY
        },
        radius: Radius::new(5.0),
    };
    let mut sphere_system = system(PrecipitationTemplate::Quad, sphere);
    sphere_system.emitter.emission.birth_rate = 3.0;

    let geometry = build_system(&sphere_system);

    assert!(!geometry.spawn.is_box());
    assert_eq!(geometry.spawn.x(), Offset::ZERO);
    approx_vec(geometry.bounds.min, [-5.0, -5.0, 0.0]);
    approx_vec(geometry.bounds.max, [5.0, 5.0, 0.0]);

    for particle in 0..3 {
        let seed = geometry.vertices[particle * 4].seed;
        let distance = ((seed.x - 10.0).powi(2) + seed.y.powi(2) + seed.z.powi(2)).sqrt();
        assert!(distance <= 5.0001, "{seed:?} distance {distance}");
    }

    let cylinder = PrecipitationVolume::Cylinder {
        transform: PrecipitationTransform {
            translation: Offset::new(0.0, 20.0, 0.0),
            ..PrecipitationTransform::IDENTITY
        },
        dimensions: CylinderDimensions {
            radius: 4.0,
            height: 6.0,
        },
    };
    let mut cylinder_system = system(PrecipitationTemplate::Quad, cylinder);
    cylinder_system.emitter.emission.birth_rate = 3.0;

    let geometry = build_system(&cylinder_system);

    approx_vec(geometry.bounds.min, [-4.0, -4.0, 0.0]);
    approx_vec(geometry.bounds.max, [4.0, 4.0, 0.0]);

    for particle in 0..3 {
        let seed = geometry.vertices[particle * 4].seed;
        assert!(seed.x.hypot(seed.y - 20.0) <= 4.0001, "{seed:?}");
        assert!(seed.z.abs() <= 3.0, "{seed:?}");
    }
}

fn mesh_system(emission_type: u32) -> PrecipitationSystem {
    let transform = PrecipitationTransform {
        translation: Offset::new(10.0, 0.0, 0.0),
        ..PrecipitationTransform::IDENTITY
    };
    let geometry = triangle_mesh();
    let template = PrecipitationTemplate::Mesh {
        geometry: geometry.clone(),
    };
    let volume = PrecipitationVolume::Mesh {
        transform,
        mesh: geometry,
        emission: MeshEmission::new(emission_type),
    };
    let mut system = system(template, volume);
    system.emitter.emission.birth_rate = 1.0;
    system.emitter.parameters.life_span = 1.0;

    system
}

fn barycentric_weights(point: Position) -> [f32; 3] {
    let x = (point.x - 10.0) / 2.0;
    let y = point.y / 4.0;

    [x, y, 1.0 - x - y]
}

#[test]
fn samples_mesh_emitter_modes_and_repeats_mesh_template() {
    let center = build_system(&mesh_system(1));
    assert_eq!(center.vertices.len(), 3);
    assert_eq!(center.indices, [0, 1, 2]);

    let seed = center.vertices[0].seed;
    approx_vec(seed, [10.0 + 2.0 / 3.0, 4.0 / 3.0, 0.0]);

    let face = build_system(&mesh_system(3));
    let weights = barycentric_weights(face.vertices[0].seed);
    assert!(weights.iter().all(|weight| *weight >= -1e-4), "{weights:?}");
    assert!((weights.iter().sum::<f32>() - 1.0).abs() < 1e-4);

    let edge = build_system(&mesh_system(2));
    let expected = [
        Position::from_xz(11.0, 0.0),
        Position::from_xy(11.0, 2.0),
        Position::from_xy(10.0, 2.0),
    ];
    assert!(expected.iter().any(|point| {
        let seed = edge.vertices[0].seed;
        (seed.x - point.x).abs() < 1e-4
            && (seed.y - point.y).abs() < 1e-4
            && (seed.z - point.z).abs() < 1e-4
    }));

    let edge_random = build_system(&mesh_system(4));
    let weights = barycentric_weights(edge_random.vertices[0].seed);
    assert!(weights.iter().all(|weight| *weight >= -1e-4), "{weights:?}");
    assert!(
        weights.iter().any(|weight| weight.abs() < 1e-4),
        "{weights:?}"
    );
}

#[test]
fn caps_quad_geometry_at_the_sixteen_bit_vertex_limit() {
    let mut system = two_meter_quad_system();
    system.emitter.emission.birth_rate = 20_000.0;

    let geometry = build_system(&system);

    assert_eq!(geometry.particle_count.value(), 0x3fff);
    assert_eq!(geometry.vertices.len(), 0x3fff * 4);
    assert_eq!(geometry.indices.len(), 0x3fff * 6);
}

#[test]
fn caps_mesh_template_at_the_sixteen_bit_vertex_limit() {
    let mut system = mesh_system(0);
    system.emitter.emission.birth_rate = 30_000.0;

    let built = build_system(&system);

    assert_eq!(built.particle_count.value(), 0xffff / 3);
    assert_eq!(built.vertices.len(), 0xffff);
    assert_eq!(built.indices.len(), (0xffff / 3) * 3);
}

/// Asserts the mesh position, seed and UV attributes mirror encoded vertices.
fn assert_mesh_vertex_attributes(
    mesh: &Mesh,
    geometry: &crate::precipitation::geometry::PrecipitationGeometry,
) {
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("positions");
    };
    let Some(VertexAttributeValues::Float32x3(seeds)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
    else {
        panic!("seeds");
    };
    let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else {
        panic!("uvs");
    };
    assert_eq!(positions.len(), 8);
    assert_eq!(seeds.len(), 8);
    assert_eq!(uvs.len(), 8);
    assert_eq!(
        positions[0],
        [
            geometry.vertices[0].position.x,
            geometry.vertices[0].position.y,
            geometry.vertices[0].position.z
        ]
    );
    assert_eq!(
        seeds[4],
        [
            geometry.vertices[4].seed.x,
            geometry.vertices[4].seed.y,
            geometry.vertices[4].seed.z
        ]
    );
    assert_eq!(
        uvs[2],
        [geometry.vertices[2].uv.x, geometry.vertices[2].uv.y]
    );
}

#[test]
fn encodes_template_seed_uv_and_particle_index_in_the_mesh() {
    let mut system = two_meter_quad_system();
    system.emitter.emission.birth_rate = 2.0;

    let geometry = build_system(&system);
    let mesh = geometry.bevy_mesh();
    assert_mesh_vertex_attributes(&mesh, &geometry);

    let Some(VertexAttributeValues::Float32x4(particles)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        panic!("particles");
    };
    assert_eq!(particles.len(), 8);
    assert_eq!(particles[0][0], 0.0);
    assert_eq!(particles[4][0], 1.0);
    assert!(particles[0][1] >= 0.0 && particles[0][1] <= 1.0);
    assert_eq!(particles[0][1], geometry.vertices[0].particle_seed.phase());
    assert_eq!(particles[0][2], 0.0);
}

mod retail;
mod visibility;
