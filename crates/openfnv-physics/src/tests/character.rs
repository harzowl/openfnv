//! Wall sliding and step tests for the kinematic character.

use openfnv_core::{
    Acceleration, Direction, Extents, PlanarDirection, Position, Seconds, Triangle,
};

use super::{flat_heights, settle_character, step_character};
use crate::{CharacterConfig, PhysicsWorld};

fn rotated_box(center: Position, half: Extents, angle: f32) -> Vec<Position> {
    let (sine, cosine) = angle.sin_cos();

    openfnv_test_support::box_hull(Position::ZERO, half)
        .into_iter()
        .map(|point| {
            Position::new(
                center.x + point.x * cosine - point.y * sine,
                center.y + point.x * sine + point.y * cosine,
                center.z + point.z,
            )
        })
        .collect()
}

fn add_wall(world: &mut PhysicsWorld, hull: bool, center: Position, angle: f32) {
    let vertices = rotated_box(center, Extents::new(10.0, 400.0, 100.0), angle);

    if hull {
        assert!(world.add_static_convex_hull(&vertices).is_some());

        return;
    }

    let triangles = [
        Triangle::new(0, 1, 3),
        Triangle::new(0, 3, 2),
        Triangle::new(4, 6, 7),
        Triangle::new(4, 7, 5),
        Triangle::new(0, 4, 5),
        Triangle::new(0, 5, 1),
        Triangle::new(2, 3, 7),
        Triangle::new(2, 7, 6),
        Triangle::new(0, 2, 6),
        Triangle::new(0, 6, 4),
        Triangle::new(1, 5, 7),
        Triangle::new(1, 7, 3),
    ];

    assert!(world.add_static_trimesh(&vertices, &triangles).is_some());
}

fn hug_and_slide(hull: bool, along: f32, into: f32) -> f32 {
    let angle = 131.0f32.to_radians();
    let normal = PlanarDirection::new(angle.cos(), angle.sin());
    let tangent = PlanarDirection::new(-angle.sin(), angle.cos());
    let center = Position::new(
        -71_800.0 + normal.x * 200.0,
        2500.0 + normal.y * 200.0,
        100.0,
    );
    let mut world = PhysicsWorld::new(Acceleration::new(0.0, 0.0, -800.0));
    let _ = world.add_terrain(-18, 0, &flat_heights());
    add_wall(&mut world, hull, center, angle);

    let start = Position::new(
        center.x - normal.x * 29.66,
        center.y - normal.y * 29.66,
        66.6,
    );
    let mut character = world.add_character(start, CharacterConfig::default());
    world.step(Seconds::new(1.0 / 60.0));
    settle_character(&mut world, &mut character);

    for _ in 0..30 {
        step_character(&mut world, &mut character, normal);
    }

    let before = world.character_position(&character).expect("hugged");
    let direction = PlanarDirection::new(
        tangent.x * along + normal.x * into,
        tangent.y * along + normal.y * into,
    );

    for _ in 0..30 {
        step_character(&mut world, &mut character, direction);
    }

    let after = world.character_position(&character).expect("slid");

    (after.x - before.x) * tangent.x + (after.y - before.y) * tangent.y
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
    let mut world = PhysicsWorld::new(Acceleration::new(0.0, 0.0, -800.0));
    let terrain = world.add_terrain(-18, 0, &flat_heights()).expect("terrain");

    let position = world.body_position(terrain).expect("terrain body");

    assert!((position.x + 71_680.0).abs() < 0.01, "{position:?}");
    assert!((position.y - 2048.0).abs() < 0.01, "{position:?}");
    assert!(position.z.abs() < 0.01, "{position:?}");
}

#[test]
fn character_steps_onto_a_low_ledge() {
    let mut world = PhysicsWorld::new(Acceleration::new(0.0, 0.0, -800.0));
    let _ = world.add_terrain(0, 0, &flat_heights());
    world.add_static_box(
        Position::new(2098.0, 2048.0, 10.0),
        Extents::new(20.0, 200.0, 10.0),
    );

    let mut character = world.add_character(
        Position::new(2048.0, 2048.0, 66.6),
        CharacterConfig::default(),
    );
    world.step(Seconds::new(1.0 / 60.0));
    settle_character(&mut world, &mut character);

    let mut peak = 0.0f32;

    for _ in 0..30 {
        step_character(&mut world, &mut character, PlanarDirection::new(1.0, 0.0));

        let position = world.character_position(&character).expect("stepped");
        peak = peak.max(position.z);
    }

    let end = world.character_position(&character).expect("ended");
    assert!(peak > 80.0, "{peak}");
    assert!(end.x > 2100.0, "{end:?}");
}

fn cross(a: Direction, b: Direction) -> Direction {
    Direction::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

fn normalize(v: Direction) -> Direction {
    let length = (v.x * v.x + v.y * v.y + v.z * v.z).sqrt();

    Direction::new(v.x / length, v.y / length, v.z / length)
}

fn add_plane_quad(
    vertices: &mut Vec<Position>,
    triangles: &mut Vec<Triangle>,
    center: Position,
    normal: Direction,
) {
    let helper = if normal.z.abs() < 0.9 {
        Direction::new(0.0, 0.0, 1.0)
    } else {
        Direction::new(1.0, 0.0, 0.0)
    };
    let tangent = normalize(cross(helper, normal));
    let bitangent = cross(normal, tangent);
    let reach = 17.66 + 0.1 + 48.44 * normal.z.abs();
    let base = Position::new(
        center.x - normal.x * reach,
        center.y - normal.y * reach,
        center.z - normal.z * reach,
    );
    let length = 500.0;
    let first = vertices.len() as u32;

    for (su, sv) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        vertices.push(Position::new(
            base.x + (tangent.x * su + bitangent.x * sv) * length,
            base.y + (tangent.y * su + bitangent.y * sv) * length,
            base.z + (tangent.z * su + bitangent.z * sv) * length,
        ));
    }

    triangles.push(Triangle::new(first, first + 1, first + 2));
    triangles.push(Triangle::new(first, first + 2, first + 3));
}

#[test]
fn contact_planes_include_both_faces_of_one_trimesh() {
    let mut world = PhysicsWorld::new(Acceleration::new(0.0, 0.0, -800.0));
    let center = Position::new(-70_000.0, 2000.0, 66.2);
    let normals = [
        normalize(Direction::new(-0.882, 0.471, 0.0)),
        normalize(Direction::new(-0.774, -0.530, 0.347)),
    ];
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();

    for normal in normals {
        add_plane_quad(&mut vertices, &mut triangles, center, normal);
    }

    assert!(world.add_static_trimesh(&vertices, &triangles).is_some());

    let character = world.add_character(center, CharacterConfig::default());
    world.step(Seconds::new(1.0 / 60.0));

    let position = crate::world::to_rapier_point([center.x, center.y, center.z]);
    let planes = world.nearby_contact_planes(&character, position);
    let desired = normalize(Direction::new(0.972, 0.234, 0.0));
    let move_vector = crate::world::to_rapier_point([desired.x, desired.y, desired.z]);
    let projected = planes.project(move_vector);

    assert!(
        projected.length() < 1.0e-3,
        "character can escape between faces: {projected:?}"
    );
}
