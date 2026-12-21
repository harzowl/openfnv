use openfnv_core::{Position, TransformMatrix};
use openfnv_formats_nif::{Material, Mesh, Segment};

use super::*;

/// Builds one synthetic object mesh with the supplied segment table.
fn test_mesh(segments: Vec<Segment>) -> Mesh {
    let mut geometry = crate::tests::geometry();
    geometry.positions = vec![
        Position::from_xz(0.0, 0.0),
        Position::from_xz(1.0, 0.0),
        Position::from_xy(0.0, 1.0),
        Position::from_xy(1.0, 1.0),
    ];
    geometry.indices = vec![0, 1, 2, 1, 3, 2];
    geometry.bounds.radius = openfnv_formats_nif::Radius::new(1.0);

    Mesh {
        name: None,
        world: TransformMatrix::IDENTITY,
        geometry,
        material: Material::default(),
        segments,
        skin: None,
    }
}

#[test]
fn segments_keep_material_and_cell_mapping_even_with_zero_flags() {
    let key = ObjectBlockKey {
        worldspace: FormId::from_raw(0x800),
        node: LodNodeKey {
            level: 4,
            x: -16,
            y: 0,
        },
        detail: ObjectBlockDetail::new(false),
    };
    let segments = object_segments(
        &test_mesh(vec![
            Segment {
                flags: 0,
                first_triangle: 0,
                triangles: 1,
            },
            Segment {
                flags: 0,
                first_triangle: 1,
                triangles: 1,
            },
        ]),
        key,
        3,
    );

    assert_eq!(segments.len(), 2);
    assert_eq!(segments[0].cell, Some(CellCoordinate::new(-16, 0)));
    assert_eq!(segments[1].cell, Some(CellCoordinate::new(-16, 1)));
    assert!(segments.iter().all(|segment| segment.material.index() == 3));
}

#[test]
fn unsegmented_shapes_use_the_shape_material_and_no_cell() {
    let key = ObjectBlockKey {
        worldspace: FormId::from_raw(0x800),
        node: LodNodeKey {
            level: 4,
            x: 0,
            y: 0,
        },
        detail: ObjectBlockDetail::new(false),
    };
    let segments = object_segments(&test_mesh(Vec::new()), key, 2);

    assert_eq!(segments.len(), 1);
    assert_eq!(segments[0].cell, None);
    assert_eq!(segments[0].material.index(), 2);
}
