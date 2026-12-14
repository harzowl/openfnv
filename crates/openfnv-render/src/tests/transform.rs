//! Reference transform tests.

use openfnv_core::FormId;
use openfnv_data::{CollectionPlacement, Reference, Rotation, Transform, Vector3};

use openfnv_formats_nif::{Material, Mesh, Scene};

use crate::{multiply, place_mesh, place_scene, placement_transform, reference_transform};

fn reference(position: [f32; 3], rotation: [f32; 3], scale: f32) -> Reference {
    Reference {
        editor_id: None,
        base: FormId::from_raw(1),
        transform: Transform::new(
            Vector3 {
                x: position[0],
                y: position[1],
                z: position[2],
            },
            Rotation::new(rotation[0], rotation[1], rotation[2]),
        ),
        scale,
        initially_disabled: false,
        enable_parent: None,
        teleport: None,
    }
}

fn corner() -> Reference {
    reference(
        [0.0; 3],
        [
            std::f32::consts::FRAC_PI_2,
            0.0,
            std::f32::consts::FRAC_PI_2,
        ],
        1.0,
    )
}

fn apply(transform: &[[f32; 4]; 4], point: [f32; 3]) -> [f32; 3] {
    [
        transform[0][0] * point[0]
            + transform[0][1] * point[1]
            + transform[0][2] * point[2]
            + transform[0][3],
        transform[1][0] * point[0]
            + transform[1][1] * point[1]
            + transform[1][2] * point[2]
            + transform[1][3],
        transform[2][0] * point[0]
            + transform[2][1] * point[1]
            + transform[2][2] * point[2]
            + transform[2][3],
    ]
}

fn close(left: [f32; 3], right: [f32; 3]) {
    for (left, right) in left.into_iter().zip(right) {
        assert!((left - right).abs() < 1e-5, "{left} != {right}");
    }
}

#[test]
fn identity_keeps_a_point() {
    let transform = reference_transform(&reference([0.0; 3], [0.0; 3], 1.0));

    close(apply(&transform, [1.0, 2.0, 3.0]), [1.0, 2.0, 3.0]);
}

#[test]
fn rotates_around_each_axis() {
    let quarter = std::f32::consts::FRAC_PI_2;
    let x = reference_transform(&reference([0.0; 3], [quarter, 0.0, 0.0], 1.0));
    let z = reference_transform(&reference([0.0; 3], [0.0, 0.0, quarter], 1.0));

    close(apply(&x, [0.0, 1.0, 0.0]), [0.0, 0.0, -1.0]);
    close(apply(&z, [1.0, 0.0, 0.0]), [0.0, -1.0, 0.0]);
}

#[test]
fn applies_x_before_z() {
    let transform = reference_transform(&corner());

    close(apply(&transform, [0.0, 1.0, 0.0]), [1.0, 0.0, 0.0]);
}

#[test]
fn keeps_wall_art_vertical() {
    let transform = reference_transform(&corner());
    let normal = apply(&transform, [0.0, -1.0, 0.0]);

    assert!(normal[2].abs() < 1e-5, "{normal:?}");
}

#[test]
fn keeps_a_long_prop_horizontal() {
    let transform = reference_transform(&reference([0.0; 3], [4.824, -0.559, 4.624], 1.0));
    let long_axis = apply(&transform, [0.0, 1.0, 0.0]);

    assert!(long_axis[2].abs() < 0.1, "{long_axis:?}");
}

#[test]
fn scales_then_translates() {
    let transform = reference_transform(&reference([10.0, 20.0, 30.0], [0.0; 3], 2.0));

    close(apply(&transform, [1.0, 1.0, 1.0]), [12.0, 22.0, 32.0]);
}

fn mesh(translation: [f32; 3]) -> Mesh {
    Mesh {
        name: Some("mesh".to_string()),
        world: [
            [1.0, 0.0, 0.0, translation[0]],
            [0.0, 1.0, 0.0, translation[1]],
            [0.0, 0.0, 1.0, translation[2]],
            [0.0, 0.0, 0.0, 1.0],
        ],
        geometry: super::geometry(),
        material: Material::default(),
    }
}

fn translation(mesh: &Mesh) -> [f32; 3] {
    [mesh.world[0][3], mesh.world[1][3], mesh.world[2][3]]
}

#[test]
fn places_a_mesh_under_a_reference() {
    let reference = reference([10.0, 20.0, 30.0], [0.0; 3], 1.0);
    let placed = place_mesh(&mesh([1.0, 0.0, 0.0]), &reference_transform(&reference));

    close(translation(&placed), [11.0, 20.0, 30.0]);
}

#[test]
fn rotates_a_mesh_with_its_reference() {
    let quarter = std::f32::consts::FRAC_PI_2;
    let reference = reference([0.0; 3], [0.0, 0.0, quarter], 1.0);
    let placed = place_mesh(&mesh([1.0, 0.0, 0.0]), &reference_transform(&reference));

    close(translation(&placed), [0.0, -1.0, 0.0]);
}

#[test]
fn places_a_whole_scene() {
    let scene = Scene {
        meshes: vec![mesh([1.0, 0.0, 0.0]), mesh([0.0, 2.0, 0.0])],
    };
    let placed = place_scene(&scene, &reference([10.0, 0.0, 0.0], [0.0; 3], 1.0));

    assert_eq!(placed.len(), 2);
    close(translation(&placed[0]), [11.0, 0.0, 0.0]);
    close(translation(&placed[1]), [10.0, 2.0, 0.0]);
}

#[test]
fn places_a_collection_part_under_a_reference() {
    let part = CollectionPlacement {
        transform: Transform::new(
            Vector3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            Rotation::ZERO,
        ),
        scale: 1.0,
    };
    let reference = reference(
        [10.0, 0.0, 0.0],
        [0.0, 0.0, std::f32::consts::FRAC_PI_2],
        1.0,
    );
    let transform = multiply(
        &reference_transform(&reference),
        &placement_transform(&part),
    );

    close(apply(&transform, [0.0, 0.0, 0.0]), [10.0, -1.0, 0.0]);
}

#[test]
fn a_part_placement_scales_and_rotates() {
    let part = CollectionPlacement {
        transform: Transform::new(
            Vector3 {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
            Rotation::yaw(std::f32::consts::FRAC_PI_2),
        ),
        scale: 2.0,
    };

    close(
        apply(&placement_transform(&part), [1.0, 0.0, 0.0]),
        [1.0, 0.0, 3.0],
    );
}
