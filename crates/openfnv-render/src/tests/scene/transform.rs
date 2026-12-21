//! Reference transform tests.

use openfnv_core::{FormId, Position, Radians, TransformMatrix, TransformRow};
use openfnv_data::{CollectionPlacement, Reference, Rotation, Transform};

use openfnv_formats_nif::{Material, Mesh, Scene};

use crate::PlacedMesh;

type PlacementScale = <CollectionPlacement as std::ops::Deref>::Target;

fn reference_metadata(scale: f32) -> openfnv_data::ReferenceMetadata {
    openfnv_data::ReferenceMetadata {
        scale,
        initially_disabled: false,
        ..Default::default()
    }
}

fn reference(transform: Transform, scale: f32) -> Reference {
    Reference {
        editor_id: None,
        base: FormId::from_raw(1),
        transform,
        metadata: reference_metadata(scale),
        enable_parent: None,
        teleport: None,
        ..Default::default()
    }
}

fn corner() -> Reference {
    let quarter = std::f32::consts::FRAC_PI_2;

    reference(
        Transform::new(
            Position::ZERO,
            Rotation::new(Radians::new(quarter), Radians::ZERO, Radians::new(quarter)),
        ),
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
    let transform =
        reference(Transform::new(Position::ZERO, Rotation::ZERO), 1.0).world_transform();

    close(
        apply(&transform, Position::new(1.0, 2.0, 3.0)),
        Position::new(1.0, 2.0, 3.0),
    );
}

#[test]
fn rotates_around_each_axis() {
    let quarter = std::f32::consts::FRAC_PI_2;
    let x = reference(
        Transform::new(
            Position::ZERO,
            Rotation::new(Radians::new(quarter), Radians::ZERO, Radians::ZERO),
        ),
        1.0,
    )
    .world_transform();
    let z = reference(
        Transform::new(Position::ZERO, Rotation::yaw(Radians::new(quarter))),
        1.0,
    )
    .world_transform();

    close(
        apply(&x, Position::from_xy(0.0, 1.0)),
        Position::from_xz(0.0, -1.0),
    );
    close(
        apply(&z, Position::from_xz(1.0, 0.0)),
        Position::from_xy(0.0, -1.0),
    );
}

#[test]
fn applies_x_before_z() {
    let transform = corner().world_transform();

    close(
        apply(&transform, Position::from_xy(0.0, 1.0)),
        Position::from_xz(1.0, 0.0),
    );
}

#[test]
fn keeps_wall_art_vertical() {
    let transform = corner().world_transform();
    let normal = apply(&transform, Position::from_xy(0.0, -1.0));

    assert!(normal.z.abs() < 1e-5, "{normal:?}");
}

#[test]
fn keeps_a_long_prop_horizontal() {
    let transform = reference(
        Transform::new(
            Position::ZERO,
            Rotation::new(
                Radians::new(4.824),
                Radians::new(-0.559),
                Radians::new(4.624),
            ),
        ),
        1.0,
    )
    .world_transform();
    let long_axis = apply(&transform, Position::from_xy(0.0, 1.0));

    assert!(long_axis.z.abs() < 0.1, "{long_axis:?}");
}

#[test]
fn scales_then_translates() {
    let transform = reference(
        Transform::new(Position::new(10.0, 20.0, 30.0), Rotation::ZERO),
        2.0,
    )
    .world_transform();

    close(
        apply(&transform, Position::new(1.0, 1.0, 1.0)),
        Position::new(12.0, 22.0, 32.0),
    );
}

fn mesh(translation: Position) -> Mesh {
    Mesh {
        name: Some("mesh".to_string()),
        world: TransformMatrix::from_rows(
            TransformRow::x_row(1.0, translation.x),
            TransformRow::y_row(1.0, translation.y),
            TransformRow::z_row(1.0, translation.z),
        ),
        geometry: super::super::geometry(),
        material: Material::default(),
        segments: Vec::new(),
        skin: None,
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
fn placed_at(transform: Transform) -> PlacedMesh<'static> {
    let reference = reference(transform, 1.0);
    let source = Box::leak(Box::new(mesh(Position::from_xz(1.0, 0.0))));

    PlacedMesh::place(source, &reference.world_transform())
}

#[test]
fn places_a_mesh_under_a_reference() {
    let placed = placed_at(Transform::new(
        Position::new(10.0, 20.0, 30.0),
        Rotation::ZERO,
    ));

    close(translation(&placed), Position::new(11.0, 20.0, 30.0));
}

#[test]
fn rotates_a_mesh_with_its_reference() {
    let quarter = std::f32::consts::FRAC_PI_2;
    let placed = placed_at(Transform::new(
        Position::ZERO,
        Rotation::yaw(Radians::new(quarter)),
    ));

    close(translation(&placed), Position::from_xy(0.0, -1.0));
}

#[test]
fn places_a_whole_scene() {
    let scene = Scene {
        meshes: vec![
            mesh(Position::from_xz(1.0, 0.0)),
            mesh(Position::from_xy(0.0, 2.0)),
        ],
    };
    let placed = PlacedMesh::from_scene(
        &scene,
        &reference(
            Transform::new(Position::from_xz(10.0, 0.0), Rotation::ZERO),
            1.0,
        ),
    );

    assert_eq!(placed.len(), 2);
    close(translation(&placed[0]), Position::from_xz(11.0, 0.0));
    close(translation(&placed[1]), Position::from_xy(10.0, 2.0));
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
        uniform_scale: PlacementScale { scale: 1.0 },
    };
    let reference = reference(
        Transform::new(
            Position::from_xz(10.0, 0.0),
            Rotation::yaw(Radians::new(std::f32::consts::FRAC_PI_2)),
        ),
        1.0,
    );
    let transform = reference
        .world_transform()
        .multiply(&part.local_transform());

    close(
        apply(&transform, Position::from_xz(0.0, 0.0)),
        Position::from_xy(10.0, -1.0),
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
        uniform_scale: PlacementScale { scale: 2.0 },
    };

    close(
        apply(&part.local_transform(), Position::from_xz(1.0, 0.0)),
        Position::from_xz(1.0, 3.0),
    );
}
