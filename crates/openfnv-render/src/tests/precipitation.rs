//! Precipitation geometry, material, visibility and retail-model tests.

use bevy::mesh::{Mesh, VertexAttributeValues};
use openfnv_core::FormId;
use openfnv_data::{Cell as CellData, Named, RecordKind};
use openfnv_formats_nif::{
    Nif, PrecipitationBillboard, PrecipitationEmitter, PrecipitationMesh, PrecipitationSystem,
    PrecipitationTemplate, PrecipitationTransform, PrecipitationVolume,
};

use crate::precipitation::geometry::{PrecipitationGeometry, build_geometry};
use crate::precipitation::root::geometry_mesh;
use crate::sky::SkyLook;

fn approx(actual: f32, expected: f32) {
    openfnv_test_support::assert_close(actual, expected, 1e-4);
}

fn approx_vec(actual: [f32; 3], expected: [f32; 3]) {
    openfnv_test_support::assert_close_vec(actual, expected, 1e-4);
}

fn emitter(volume: PrecipitationVolume) -> PrecipitationEmitter {
    PrecipitationEmitter {
        speed: 0.0,
        speed_variation: 0.0,
        declination: 0.0,
        declination_variation: 0.0,
        planar_angle: 0.0,
        planar_angle_variation: 0.0,
        initial_radius: 1.0,
        life_span: 1.0,
        birth_rate: 1.0,
        volume,
    }
}

fn system(template: PrecipitationTemplate, volume: PrecipitationVolume) -> PrecipitationSystem {
    PrecipitationSystem {
        billboard: PrecipitationBillboard::CameraUp,
        texture: None,
        emitter: emitter(volume),
        rotation_speed: 0.0,
        gravity: [0.0; 3],
        grow_fade: None,
        placement: PrecipitationTransform::IDENTITY,
        world_space: false,
        template,
    }
}

fn box_volume(translation: [f32; 3], dimensions: [f32; 3]) -> PrecipitationVolume {
    PrecipitationVolume::Box {
        transform: PrecipitationTransform {
            translation,
            ..PrecipitationTransform::IDENTITY
        },
        width: dimensions[0],
        height: dimensions[1],
        depth: dimensions[2],
    }
}

fn triangle_mesh() -> PrecipitationMesh {
    PrecipitationMesh {
        positions: vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 4.0, 0.0]],
        uvs: vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0]],
        indices: vec![0, 1, 2],
        bound_center: [0.0, 0.0, 0.0],
        bound_radius: 5.0,
    }
}

fn decode(nif: &Nif) -> PrecipitationSystem {
    let model = nif
        .parse_precipitation_model()
        .expect("precipitation model");

    model.systems.into_iter().next().expect("system")
}

fn build_system(system: &PrecipitationSystem) -> PrecipitationGeometry {
    build_geometry(system, 17).expect("geometry")
}

#[test]
fn builds_quad_templates_and_particle_seeds() {
    let mut system = system(
        PrecipitationTemplate::Quad,
        box_volume([0.0, 0.0, 100.0], [8.0, 6.0, 4.0]),
    );
    system.emitter.initial_radius = 1.5;
    system.emitter.speed = 4.0;
    system.emitter.birth_rate = 2.0;
    system.emitter.life_span = 1.0;

    let geometry = build_system(&system);

    assert_eq!(geometry.particle_count, 2);
    assert_eq!(geometry.vertices.len(), 8);
    assert_eq!(geometry.indices, [0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7]);
    approx_vec(geometry.velocity, [0.0, 0.0, 4.0]);
    approx_vec(geometry.min_position, [-4.0, -3.0, 100.0]);
    approx_vec(geometry.max_position, [4.0, 3.0, 104.0]);

    for particle in 0..2 {
        let base = particle * 4;
        let seed = geometry.vertices[base].seed;

        assert_eq!(usize::from(geometry.vertices[base].particle), particle);
        assert!(seed[0].abs() <= 4.0);
        assert!(seed[1].abs() <= 3.0);
        assert!((seed[2] - 100.0).abs() <= 4.0);

        for (offset, (position, uv)) in [
            ([-1.5, 0.0, -1.5], [0.0, 1.0]),
            ([1.5, 0.0, -1.5], [1.0, 1.0]),
            ([1.5, 0.0, 1.5], [1.0, 0.0]),
            ([-1.5, 0.0, 1.5], [0.0, 0.0]),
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
}

#[test]
fn keeps_gravity_grow_fade_and_placement_for_falling_motion() {
    let mut system = system(
        PrecipitationTemplate::Quad,
        box_volume([0.0, 0.0, 0.0], [8.0, 6.0, 4.0]),
    );
    system.gravity = [0.0, 0.0, -8640.0];
    system.emitter.life_span = 0.5;
    system.emitter.birth_rate = 4.0;
    system.grow_fade = Some(openfnv_formats_nif::PrecipitationGrowFade {
        grow_time: 0.125,
        fade_time: 0.25,
        base_scale: 0.5,
    });
    system.placement = PrecipitationTransform {
        translation: [0.0, 0.0, 1024.0],
        ..PrecipitationTransform::IDENTITY
    };

    let geometry = build_system(&system);

    assert_eq!(geometry.gravity, [0.0, 0.0, -8640.0]);
    assert!(geometry.spawn_box);
    assert_eq!(geometry.spawn_x, [8.0, 0.0, 0.0]);
    assert_eq!(geometry.spawn_y, [0.0, 6.0, 0.0]);
    assert_eq!(geometry.spawn_extent, [0.0, 0.0, 4.0]);
    approx(geometry.life_span, 0.5);
    assert_eq!(geometry.grow_fade, system.grow_fade);
    assert_eq!(geometry.placement, system.placement);
    assert_eq!(geometry.vertices.len(), 8);
    assert!(geometry.vertices[0].phase >= 0.0 && geometry.vertices[0].phase <= 1.0);
    assert_eq!(geometry.vertices[0].phase, geometry.vertices[3].phase);
}

#[test]
fn rotates_velocity_and_applies_emitter_translation() {
    let rotation = [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
    let mut volume = box_volume([5.0, 6.0, 7.0], [2.0, 2.0, 2.0]);

    if let PrecipitationVolume::Box { transform, .. } = &mut volume {
        transform.rotation = rotation;
    }

    let mut system = system(PrecipitationTemplate::Quad, volume);
    system.emitter.speed = 2.0;
    system.emitter.birth_rate = 2.0;

    let geometry = build_system(&system);

    approx_vec(geometry.velocity, [0.0, 0.0, 2.0]);
    approx_vec(geometry.min_position, [-1.0, -1.0, 7.0]);
    approx_vec(geometry.max_position, [1.0, 1.0, 9.0]);
    approx_vec(geometry.spawn_origin, [5.0, 6.0, 7.0]);
    approx_vec(geometry.spawn_x, [0.0, -2.0, 0.0]);
    approx_vec(geometry.spawn_y, [2.0, 0.0, 0.0]);
    approx_vec(geometry.spawn_extent, [0.0, 0.0, 2.0]);

    for particle in 0..2 {
        let seed = geometry.vertices[particle * 4].seed;
        assert!(seed[0] >= 4.0 && seed[0] <= 6.0, "{seed:?}");
        assert!(seed[1] >= 5.0 && seed[1] <= 7.0, "{seed:?}");
        assert!(seed[2] >= 7.0 && seed[2] <= 9.0, "{seed:?}");
    }
}

#[test]
fn samples_sphere_and_cylinder_volumes() {
    let sphere = PrecipitationVolume::Sphere {
        transform: PrecipitationTransform {
            translation: [10.0, 0.0, 0.0],
            ..PrecipitationTransform::IDENTITY
        },
        radius: 5.0,
    };
    let mut sphere_system = system(PrecipitationTemplate::Quad, sphere);
    sphere_system.emitter.birth_rate = 3.0;

    let geometry = build_system(&sphere_system);

    assert!(!geometry.spawn_box);
    assert_eq!(geometry.spawn_x, [0.0; 3]);
    approx_vec(geometry.min_position, [-5.0, -5.0, 0.0]);
    approx_vec(geometry.max_position, [5.0, 5.0, 0.0]);

    for particle in 0..3 {
        let seed = geometry.vertices[particle * 4].seed;
        let distance = ((seed[0] - 10.0).powi(2) + seed[1].powi(2) + seed[2].powi(2)).sqrt();
        assert!(distance <= 5.0001, "{seed:?} distance {distance}");
    }

    let cylinder = PrecipitationVolume::Cylinder {
        transform: PrecipitationTransform {
            translation: [0.0, 20.0, 0.0],
            ..PrecipitationTransform::IDENTITY
        },
        radius: 4.0,
        height: 6.0,
    };
    let mut cylinder_system = system(PrecipitationTemplate::Quad, cylinder);
    cylinder_system.emitter.birth_rate = 3.0;

    let geometry = build_system(&cylinder_system);

    approx_vec(geometry.min_position, [-4.0, -4.0, 0.0]);
    approx_vec(geometry.max_position, [4.0, 4.0, 0.0]);

    for particle in 0..3 {
        let seed = geometry.vertices[particle * 4].seed;
        assert!(seed[0].hypot(seed[1] - 20.0) <= 4.0001, "{seed:?}");
        assert!(seed[2].abs() <= 3.0, "{seed:?}");
    }
}

fn mesh_system(emission_type: u32) -> PrecipitationSystem {
    let transform = PrecipitationTransform {
        translation: [10.0, 0.0, 0.0],
        ..PrecipitationTransform::IDENTITY
    };
    let geometry = triangle_mesh();
    let template = PrecipitationTemplate::Mesh {
        geometry: geometry.clone(),
    };
    let volume = PrecipitationVolume::Mesh {
        transform,
        mesh: geometry,
        emission_type,
    };
    let mut system = system(template, volume);
    system.emitter.birth_rate = 1.0;
    system.emitter.life_span = 1.0;
    system
}

fn barycentric_weights(point: [f32; 3]) -> [f32; 3] {
    let x = (point[0] - 10.0) / 2.0;
    let y = point[1] / 4.0;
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
    let expected = [[11.0, 0.0, 0.0], [11.0, 2.0, 0.0], [10.0, 2.0, 0.0]];
    assert!(expected.iter().any(|point| {
        edge.vertices[0]
            .seed
            .iter()
            .zip(point)
            .all(|(a, b)| (a - b).abs() < 1e-4)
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
    let mut system = system(
        PrecipitationTemplate::Quad,
        box_volume([0.0; 3], [2.0, 2.0, 2.0]),
    );
    system.emitter.birth_rate = 20_000.0;

    let geometry = build_system(&system);

    assert_eq!(geometry.particle_count, 0x3fff);
    assert_eq!(geometry.vertices.len(), 0x3fff * 4);
    assert_eq!(geometry.indices.len(), 0x3fff * 6);
}

#[test]
fn caps_mesh_template_at_the_sixteen_bit_vertex_limit() {
    let mut system = mesh_system(0);
    system.emitter.birth_rate = 30_000.0;

    let built = build_system(&system);

    assert_eq!(built.particle_count, 0xffff / 3);
    assert_eq!(built.vertices.len(), 0xffff);
    assert_eq!(built.indices.len(), (0xffff / 3) * 3);
}

#[test]
fn encodes_template_seed_uv_and_particle_index_in_the_mesh() {
    let mut system = system(
        PrecipitationTemplate::Quad,
        box_volume([0.0; 3], [2.0, 2.0, 2.0]),
    );
    system.emitter.birth_rate = 2.0;

    let geometry = build_system(&system);
    let mesh = geometry_mesh(&geometry);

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
    let Some(VertexAttributeValues::Float32x4(particles)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        panic!("particles");
    };
    assert_eq!(positions.len(), 8);
    assert_eq!(seeds.len(), 8);
    assert_eq!(uvs.len(), 8);
    assert_eq!(particles.len(), 8);
    assert_eq!(positions[0], geometry.vertices[0].position);
    assert_eq!(seeds[4], geometry.vertices[4].seed);
    assert_eq!(uvs[2], geometry.vertices[2].uv);
    assert_eq!(particles[0][0], 0.0);
    assert_eq!(particles[4][0], 1.0);
    assert!(particles[0][1] >= 0.0 && particles[0][1] <= 1.0);
    assert_eq!(particles[0][1], geometry.vertices[0].phase);
    assert_eq!(particles[0][2], 0.0);
}

#[test]
fn precipitation_visibility_follows_sky_mode_flags() {
    let mut world = openfnv_world::World::new();
    let interior_form = world
        .add_form(FormId::from_raw(0x900), RecordKind::Cell, 0)
        .expect("form");
    let interior = world
        .add_cell(interior_form, CellData::default(), None)
        .expect("cell");
    let fake_form = world
        .add_form(FormId::from_raw(0x901), RecordKind::Cell, 0)
        .expect("form");
    let fake_data = CellData {
        named: Named {
            flags: 0x80,
            ..Named::default()
        },
        ..CellData::default()
    };
    let fake = world.add_cell(fake_form, fake_data, None).expect("cell");

    let interior_look = SkyLook::for_cell(&world, interior, 10.0).expect("interior look");
    let fake_look = SkyLook::for_cell(&world, fake, 10.0).expect("fake look");
    assert!(interior_look.interior && !interior_look.precipitation_visible);
    assert!(fake_look.interior && fake_look.precipitation_visible);
}

fn retail_nif(archive_name: &str, inner_path: &str) -> Option<Nif> {
    let archive_file = openfnv_test_support::game_data_file(archive_name)?;
    let bytes = {
        let archive = openfnv_formats_bsa::Archive::open(archive_file).ok()?;
        let path = openfnv_formats_bsa::ArchivePath::parse(inner_path).ok()?;
        let entry = archive.find(&path)?;
        archive.read_entry(entry).ok()?
    };

    Nif::from_bytes(bytes).ok()
}

#[test]
fn builds_the_retail_dlc_rain_models_when_available() {
    let Some(rain) = retail_nif(
        "HonestHearts - Main.bsa",
        r"meshes\nvdlc02\sky\nvdlc02rain.nif",
    ) else {
        return;
    };
    let system = decode(&rain);
    let geometry = build_system(&system);

    assert_eq!(geometry.particle_count, 300);
    assert_eq!(geometry.vertices.len(), 300 * 4);
    approx(geometry.min_position[0], -768.0);
    approx(geometry.max_position[0], 768.0);
    approx(geometry.min_position[1], -768.0);
    approx(geometry.max_position[1], 768.0);
    assert!(geometry.min_position[2] <= 0.0 && geometry.min_position[2] >= -1.5001);
    assert!(geometry.max_position[2] >= 0.0 && geometry.max_position[2] <= 1.5001);

    let speed = (geometry.velocity[0].powi(2)
        + geometry.velocity[1].powi(2)
        + geometry.velocity[2].powi(2))
    .sqrt();
    approx(speed, 3.0);
    approx(geometry.vertices[0].position[0], -32.0);

    let Some(rain2) = retail_nif(
        "HonestHearts - Main.bsa",
        r"meshes\nvdlc02\sky\nvdlc02rain2.nif",
    ) else {
        return;
    };
    let model = rain2.parse_precipitation_model().expect("rain2");
    assert_eq!(model.systems.len(), 3);

    let counts: Vec<u16> = model
        .systems
        .iter()
        .enumerate()
        .map(|(index, system)| {
            build_geometry(system, 17 + index as u32)
                .expect("geometry")
                .particle_count
        })
        .collect();
    assert_eq!(counts, [225, 375, 225]);
}
