use super::*;
use crate::{BlockKind, ObjectFlags, TransformScale};

fn object() -> Object {
    Object {
        name: None,
        extra_data: Vec::new(),
        controller: None,
        flags: ObjectFlags::new(0),
        translation: Offset::new(1.0, 2.0, 3.0),
        rotation: RotationMatrix::new(
            RotationRow {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
            RotationRow {
                x: -1.0,
                y: 0.0,
                z: 0.0,
            },
            RotationRow {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
        ),
        scale: TransformScale::new(2.0),
        properties: Vec::new(),
        collision: None,
    }
}

#[test]
fn recognizes_editor_markers() {
    assert!(is_editor_marker(Some("EditorMarker:0")));
    assert!(is_editor_marker(Some("EditorMarker")));
    assert!(!is_editor_marker(Some("FXGlowSimpFillRnd02:1")));
    assert!(!is_editor_marker(None));
}

#[test]
fn root_fade_node_ignores_rotation() {
    let matrix = object().node_matrix(BlockKind::FadeNode, 0);

    assert_eq!(matrix.first_row, TransformRow::x_row(2.0, 1.0));
    assert_eq!(matrix.second_row, TransformRow::y_row(2.0, 2.0));
    assert_eq!(matrix.third_row, TransformRow::z_row(2.0, 3.0));
}

#[test]
fn child_fade_node_keeps_rotation() {
    let matrix = object().node_matrix(BlockKind::FadeNode, 1);

    assert_eq!(matrix.first_row, TransformRow::y_row(2.0, 1.0));
    assert_eq!(matrix.second_row, TransformRow::x_row(-2.0, 2.0));
}
