//! Reference transform tests.

use openfnv_core::{FormId, Position, Radians, TransformMatrix, TransformRow};
use openfnv_data::{CollectionPlacement, Reference, Rotation, Transform};

use openfnv_formats_nif::{Material, Mesh, Scene};

use crate::{
    PlacedMesh, multiply, place_mesh, place_scene, placement_transform, reference_transform,
};

fn reference(position: Position, rotation: [f32; 3], scale: f32) -> Reference {
    Reference {
        editor_id: None,
        base: FormId::from_raw(1),
        transform: Transform::new(
            position,
            Rotation::new(
                Radians::new(rotation[0]),
                Radians::new(rotation[1]),
                Radians::new(rotation[2]),
            ),
        ),
        scale,
        initially_disabled: false,
        enable_parent: None,
        teleport: None,
        ..Default::default()
    }
}

fn corner() -> Reference {
    reference(
        Position::ZERO,
        [
            std::f32::consts::FRAC_PI_2,
            0.0,
            std::f32::consts::FRAC_PI_2,
        ],
        1.0,
    )
}

fn apply(transform: &TransformMatrix, point: Position) -> Position {
    let row = |values: TransformRow| {
        values.x * point.x + values.y * point.y + values.z * point.z + values.w
    };

    Position::new(
        row(transform.first_row),
        row(transform.second_row),
        row(transform.third_row),
    )
}

fn close(left: Position, right: Position) {
    assert!((left.x - right.x).abs() < 1e-5, "{left:?} != {right:?}");
    assert!((left.y - right.y).abs() < 1e-5, "{left:?} != {right:?}");
    assert!((left.z - right.z).abs() < 1e-5, "{left:?} != {right:?}");
}

#[test]
fn identity_keeps_a_point() {
    let transform = reference_transform(&reference(Position::ZERO, [0.0; 3], 1.0));

    close(
        apply(&transform, Position::new(1.0, 2.0, 3.0)),
        Position::new(1.0, 2.0, 3.0),
    );
}

#[test]
fn rotates_around_each_axis() {
    let quarter = std::f32::consts::FRAC_PI_2;
    let x = reference_transform(&reference(Position::ZERO, [quarter, 0.0, 0.0], 1.0));
    let z = reference_transform(&reference(Position::ZERO, [0.0, 0.0, quarter], 1.0));

    close(
        apply(&x, Position::new(0.0, 1.0, 0.0)),
        Position::new(0.0, 0.0, -1.0),
    );
    close(
        apply(&z, Position::new(1.0, 0.0, 0.0)),
        Position::new(0.0, -1.0, 0.0),
    );
}

#[test]
fn applies_x_before_z() {
    let transform = reference_transform(&corner());

    close(
        apply(&transform, Position::new(0.0, 1.0, 0.0)),
        Position::new(1.0, 0.0, 0.0),
    );
}

#[test]
fn keeps_wall_art_vertical() {
    let transform = reference_transform(&corner());
    let normal = apply(&transform, Position::new(0.0, -1.0, 0.0));

    assert!(normal.z.abs() < 1e-5, "{normal:?}");
}

#[test]
fn keeps_a_long_prop_horizontal() {
    let transform = reference_transform(&reference(Position::ZERO, [4.824, -0.559, 4.624], 1.0));
    let long_axis = apply(&transform, Position::new(0.0, 1.0, 0.0));

    assert!(long_axis.z.abs() < 0.1, "{long_axis:?}");
}

#[test]
fn scales_then_translates() {
    let transform = reference_transform(&reference(Position::new(10.0, 20.0, 30.0), [0.0; 3], 2.0));

    close(
        apply(&transform, Position::new(1.0, 1.0, 1.0)),
        Position::new(12.0, 22.0, 32.0),
    );
}

fn mesh(translation: Position) -> Mesh {
    Mesh {
        name: Some("mesh".to_string()),
        world: TransformMatrix::new(
            TransformRow::new(1.0, 0.0, 0.0, translation.x),
            TransformRow::new(0.0, 1.0, 0.0, translation.y),
            TransformRow::new(0.0, 0.0, 1.0, translation.z),
            TransformRow::new(0.0, 0.0, 0.0, 1.0),
        ),
        geometry: super::super::geometry(),
        material: Material::default(),
        segments: Vec::new(),
    }
}

fn translation(mesh: &PlacedMesh<'_>) -> Position {
    Position::new(
        mesh.world.first_row.w,
        mesh.world.second_row.w,
        mesh.world.third_row.w,
    )
}

/// Places the unit-offset mesh with one reference pose.
fn placed_at(position: Position, rotation: [f32; 3]) -> PlacedMesh<'static> {
    let reference = reference(position, rotation, 1.0);
    let source = Box::leak(Box::new(mesh(Position::new(1.0, 0.0, 0.0))));

    place_mesh(source, &reference_transform(&reference))
}

#[test]
fn places_a_mesh_under_a_reference() {
    let placed = placed_at(Position::new(10.0, 20.0, 30.0), [0.0; 3]);

    close(translation(&placed), Position::new(11.0, 20.0, 30.0));
}

#[test]
fn rotates_a_mesh_with_its_reference() {
    let quarter = std::f32::consts::FRAC_PI_2;
    let placed = placed_at(Position::ZERO, [0.0, 0.0, quarter]);

    close(translation(&placed), Position::new(0.0, -1.0, 0.0));
}

#[test]
fn places_a_whole_scene() {
    let scene = Scene {
        meshes: vec![
            mesh(Position::new(1.0, 0.0, 0.0)),
            mesh(Position::new(0.0, 2.0, 0.0)),
        ],
    };
    let placed = place_scene(
        &scene,
        &reference(Position::new(10.0, 0.0, 0.0), [0.0; 3], 1.0),
    );

    assert_eq!(placed.len(), 2);
    close(translation(&placed[0]), Position::new(11.0, 0.0, 0.0));
    close(translation(&placed[1]), Position::new(10.0, 2.0, 0.0));
}

#[test]
fn places_a_collection_part_under_a_reference() {
    let part = CollectionPlacement {
        transform: Transform::new(
            Position {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            Rotation::ZERO,
        ),
        scale: 1.0,
    };
    let reference = reference(
        Position::new(10.0, 0.0, 0.0),
        [0.0, 0.0, std::f32::consts::FRAC_PI_2],
        1.0,
    );
    let transform = multiply(
        &reference_transform(&reference),
        &placement_transform(&part),
    );

    close(
        apply(&transform, Position::new(0.0, 0.0, 0.0)),
        Position::new(10.0, -1.0, 0.0),
    );
}

#[test]
fn a_part_placement_scales_and_rotates() {
    let part = CollectionPlacement {
        transform: Transform::new(
            Position {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
            Rotation::yaw(Radians::new(std::f32::consts::FRAC_PI_2)),
        ),
        scale: 2.0,
    };

    close(
        apply(&placement_transform(&part), Position::new(1.0, 0.0, 0.0)),
        Position::new(1.0, 0.0, 3.0),
    );
}
