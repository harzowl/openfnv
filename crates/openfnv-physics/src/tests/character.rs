//! Wall sliding and step tests for the kinematic character.

use super::{flat_heights, settle_character, step_character};
use crate::{CharacterConfig, PhysicsWorld};

fn rotated_box(center: [f32; 3], half: [f32; 3], angle: f32) -> Vec<[f32; 3]> {
    let (sine, cosine) = angle.sin_cos();
    let mut vertices = Vec::with_capacity(8);

    for x in [-half[0], half[0]] {
        for y in [-half[1], half[1]] {
            for z in [-half[2], half[2]] {
                vertices.push([
                    center[0] + x * cosine - y * sine,
                    center[1] + x * sine + y * cosine,
                    center[2] + z,
                ]);
            }
        }
    }

    vertices
}

fn add_wall(world: &mut PhysicsWorld, hull: bool, center: [f32; 3], angle: f32) {
    let vertices = rotated_box(center, [10.0, 400.0, 100.0], angle);

    if hull {
        assert!(world.add_static_convex_hull(&vertices).is_some());
        return;
    }

    let triangles = [
        [0, 1, 3],
        [0, 3, 2],
        [4, 6, 7],
        [4, 7, 5],
        [0, 4, 5],
        [0, 5, 1],
        [2, 3, 7],
        [2, 7, 6],
        [0, 2, 6],
        [0, 6, 4],
        [1, 5, 7],
        [1, 7, 3],
    ];

    assert!(world.add_static_trimesh(&vertices, &triangles).is_some());
}

fn hug_and_slide(hull: bool, along: f32, into: f32) -> f32 {
    let angle = 131.0f32.to_radians();
    let normal = [angle.cos(), angle.sin(), 0.0];
    let tangent = [-angle.sin(), angle.cos(), 0.0];
    let center = [
        -71_800.0 + normal[0] * 200.0,
        2500.0 + normal[1] * 200.0,
        100.0,
    ];
    let mut world = PhysicsWorld::new([0.0, 0.0, -800.0]);
    let _ = world.add_terrain(-18, 0, &flat_heights());
    add_wall(&mut world, hull, center, angle);

    let start = [
        center[0] - normal[0] * 29.66,
        center[1] - normal[1] * 29.66,
        66.6,
    ];
    let mut character = world.add_character(start, CharacterConfig::default());
    world.step(1.0 / 60.0);
    settle_character(&mut world, &mut character);

    for _ in 0..30 {
        step_character(&mut world, &mut character, [normal[0], normal[1]]);
    }

    let before = world.character_position(&character).expect("hugged");
    let direction = [
        tangent[0] * along + normal[0] * into,
        tangent[1] * along + normal[1] * into,
    ];

    for _ in 0..30 {
        step_character(&mut world, &mut character, direction);
    }

    let after = world.character_position(&character).expect("slid");
    (after[0] - before[0]) * tangent[0] + (after[1] - before[1]) * tangent[1]
}

#[test]
fn character_slides_along_a_hugged_wall_in_both_directions() {
    for hull in [true, false] {
        for along in [1.0, -1.0] {
            for into in [0.0, 0.5, -0.5] {
                let moved = hug_and_slide(hull, along, into) * along;
                let expected = 308.0 * 0.5 / (1.0 + into * into).sqrt();

                assert!(
                    (moved - expected).abs() < 2.0,
                    "hull={hull} along={along} into={into}: moved {moved}, expected {expected}"
                );
            }
        }
    }
}

#[test]
fn collision_shapes_stay_centered_on_their_bodies() {
    let mut world = PhysicsWorld::new([0.0, 0.0, -800.0]);
    let terrain = world.add_terrain(-18, 0, &flat_heights());

    let position = world.body_position(terrain).expect("terrain body");

    assert!((position[0] + 71_680.0).abs() < 0.01, "{position:?}");
    assert!((position[1] - 2048.0).abs() < 0.01, "{position:?}");
    assert!(position[2].abs() < 0.01, "{position:?}");
}

#[test]
fn character_steps_onto_a_low_ledge() {
    let mut world = PhysicsWorld::new([0.0, 0.0, -800.0]);
    let _ = world.add_terrain(0, 0, &flat_heights());
    world.add_static_box([2098.0, 2048.0, 10.0], [20.0, 200.0, 10.0]);

    let mut character = world.add_character([2048.0, 2048.0, 66.6], CharacterConfig::default());
    world.step(1.0 / 60.0);
    settle_character(&mut world, &mut character);

    let mut peak = 0.0f32;

    for _ in 0..30 {
        step_character(&mut world, &mut character, [1.0, 0.0]);

        let position = world.character_position(&character).expect("stepped");
        peak = peak.max(position[2]);
    }

    let end = world.character_position(&character).expect("ended");
    assert!(peak > 80.0, "{peak}");
    assert!(end[0] > 2100.0, "{end:?}");
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();

    [v[0] / length, v[1] / length, v[2] / length]
}

fn add_plane_quad(
    vertices: &mut Vec<[f32; 3]>,
    triangles: &mut Vec<[u32; 3]>,
    center: [f32; 3],
    normal: [f32; 3],
) {
    let helper = if normal[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let tangent = normalize(cross(helper, normal));
    let bitangent = cross(normal, tangent);
    let reach = 17.66 + 0.1 + 48.44 * normal[2].abs();
    let base = [
        center[0] - normal[0] * reach,
        center[1] - normal[1] * reach,
        center[2] - normal[2] * reach,
    ];
    let length = 500.0;
    let first = vertices.len() as u32;

    for (su, sv) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        vertices.push([
            base[0] + (tangent[0] * su + bitangent[0] * sv) * length,
            base[1] + (tangent[1] * su + bitangent[1] * sv) * length,
            base[2] + (tangent[2] * su + bitangent[2] * sv) * length,
        ]);
    }

    triangles.push([first, first + 1, first + 2]);
    triangles.push([first, first + 2, first + 3]);
}

#[test]
fn contact_planes_include_both_faces_of_one_trimesh() {
    let mut world = PhysicsWorld::new([0.0, 0.0, -800.0]);
    let center = [-70_000.0, 2000.0, 66.2];
    let normals = [
        normalize([-0.882, 0.471, 0.0]),
        normalize([-0.774, -0.530, 0.347]),
    ];
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();

    for normal in normals {
        add_plane_quad(&mut vertices, &mut triangles, center, normal);
    }

    assert!(world.add_static_trimesh(&vertices, &triangles).is_some());

    let character = world.add_character(center, CharacterConfig::default());
    world.step(1.0 / 60.0);

    let position = crate::world::to_rapier_point(center);
    let planes = world.nearby_contact_planes(&character, position);
    let desired = normalize([0.972, 0.234, 0.0]);
    let move_vector = crate::world::to_rapier_point(desired);
    let projected = planes.project(move_vector);

    assert!(
        projected.length() < 1.0e-3,
        "character can escape between faces: {projected:?}"
    );
}
