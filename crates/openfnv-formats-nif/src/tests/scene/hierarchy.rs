//! Scene-building tests.

use super::super::*;
use openfnv_core::TransformMatrix;

fn scene(types: &[&[u8]], indices: &[u16], bodies: &[&[u8]]) -> crate::Scene {
    let bytes = multi_nif(types, indices, bodies, 0);
    let nif = Nif::from_bytes(bytes).expect("nif");

    nif.build_scene().expect("scene")
}

fn only_mesh(scene: &crate::Scene) -> &crate::Mesh {
    assert_eq!(scene.meshes.len(), 1);

    &scene.meshes[0]
}

#[test]
fn builds_a_scene_from_a_shape_and_geometry() {
    let scene = scene(
        &[b"NiTriStrips\0", b"NiTriShapeData\0"],
        &[0, 1],
        &[&shape_body(1), &triangle_body()],
    );

    let mesh = only_mesh(&scene);

    assert_eq!(mesh.geometry.positions.len(), 3);
    assert_eq!(mesh.geometry.indices, [0, 1, 2]);
    assert_eq!(mesh.world, TransformMatrix::IDENTITY);
}

#[test]
fn composes_a_child_transform() {
    let scene = scene(
        &[b"NiNode\0", b"NiTriStrips\0", b"NiTriShapeData\0"],
        &[0, 1, 2],
        &[&node_body(1), &shape_body(2), &triangle_body()],
    );

    let mesh = only_mesh(&scene);

    assert!((mesh.world.first_row.w - 1.0).abs() < 1e-6);
    assert!((mesh.world.second_row.w - 2.0).abs() < 1e-6);
    assert!((mesh.world.third_row.w - 3.0).abs() < 1e-6);
    assert!((mesh.world.first_row.x - 2.0).abs() < 1e-6);
}

#[test]
fn keeps_a_rotated_shape_in_file_row_order() {
    let scene = scene(
        &[b"NiTriStrips\0", b"NiTriShapeData\0"],
        &[0, 1],
        &[
            &shape_body_rotated(1, [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]),
            &triangle_body(),
        ],
    );
    let world = only_mesh(&scene).world;

    assert_eq!(world.first_row.x, 0.0);
    assert_eq!(world.first_row.y, 1.0);
    assert_eq!(world.first_row.z, 0.0);
    assert_eq!(world.second_row.x, -1.0);
    assert_eq!(world.second_row.y, 0.0);
    assert_eq!(world.second_row.z, 0.0);
    assert_eq!(world.third_row.z, 1.0);
}
