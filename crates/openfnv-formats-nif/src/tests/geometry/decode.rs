//! Geometry-data tests.

use crate::GeometryData;

use super::super::*;

fn geometry(type_name: &[u8], body: &[u8]) -> GeometryData {
    let bytes = build_nif(Spec {
        type_name,
        body,
        ..Spec::default()
    });
    let nif = Nif::from_bytes(bytes).expect("nif");

    nif.parse_geometry_data(nif.blocks()[0])
        .expect("parse")
        .expect("geometry")
}

#[test]
fn parses_triangle_geometry() {
    let data = geometry(b"NiTriShapeData\0", &triangle_body());

    assert_eq!(data.positions.len(), 3);
    assert!(data.normals.is_empty());
    assert!(data.uvs.is_empty());
    assert_eq!(data.indices, [0, 1, 2]);
    assert_eq!(data.bounds.radius.value(), 1.0);
}

#[test]
fn expands_a_strip() {
    let data = geometry(b"NiTriStripsData\0", &strips_body());

    assert_eq!(data.positions.len(), 4);
    assert_eq!(data.indices, [0, 1, 2, 1, 3, 2]);
}
