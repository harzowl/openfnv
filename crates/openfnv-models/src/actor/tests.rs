//! Skinning and skeleton pose tests.

use super::*;
use openfnv_core::TransformRow;
use openfnv_formats_nif::{GeometryData, Material, MeshSkin, SceneNode, SkinBone, SkinWeight};

/// Builds a pure translation matrix.
fn translation(x: f32, y: f32, z: f32) -> TransformMatrix {
    TransformMatrix::new(
        TransformRow::new(1.0, 0.0, 0.0, x),
        TransformRow::new(0.0, 1.0, 0.0, y),
        TransformRow::new(0.0, 0.0, 1.0, z),
        TransformRow::new(0.0, 0.0, 0.0, 1.0),
    )
}

/// Builds one named scene node with local identity.
fn node(name: &str, parent: Option<usize>, world: TransformMatrix) -> SceneNode {
    SceneNode {
        name: Some(name.to_string()),
        parent,
        local: TransformMatrix::IDENTITY,
        world,
    }
}

/// Builds one one-vertex mesh with optional skinning.
fn single_vertex_mesh(skin: Option<MeshSkin>, world: TransformMatrix) -> Mesh {
    Mesh {
        name: None,
        world,
        geometry: GeometryData {
            positions: vec![Position::new(1.0, 0.0, 0.0)],
            normals: vec![Direction::new(1.0, 0.0, 0.0)],
            ..GeometryData::default()
        },
        material: Material::default(),
        segments: Vec::new(),
        skin,
    }
}

#[test]
fn bone_rotation_moves_descendants_around_the_bone_pivot() {
    let hierarchy = vec![
        node("Bip01", None, TransformMatrix::IDENTITY),
        node("UpperArm", Some(0), translation(1.0, 0.0, 0.0)),
        node("Hand", Some(1), translation(2.0, 0.0, 0.0)),
        node("Other", Some(0), translation(0.0, 3.0, 0.0)),
    ];
    let bind_nodes = hierarchy
        .iter()
        .filter_map(|item| item.name.clone().map(|name| (name, item.world)))
        .collect();
    let rotations = [BoneRotation {
        bone: "UpperArm".to_string(),
        axis: Direction::new(0.0, 0.0, 1.0),
        angle: std::f32::consts::FRAC_PI_2,
    }];
    let posed = pose_part_nodes(&bind_nodes, &hierarchy, &rotations);
    let hand = posed
        .get("Hand")
        .expect("hand")
        .transform_point(Position::ZERO);
    let other = posed
        .get("Other")
        .expect("other")
        .transform_point(Position::ZERO);

    assert!((hand.x - 1.0).abs() < 1e-5, "{hand:?}");
    assert!((hand.y - 1.0).abs() < 1e-5, "{hand:?}");
    assert!(hand.z.abs() < 1e-5, "{hand:?}");
    assert!((other.y - 3.0).abs() < 1e-5, "{other:?}");
}

#[test]
fn skinning_applies_pose_and_falls_back_for_unskinned_meshes() {
    let skin = MeshSkin {
        bones: vec![SkinBone {
            name: Some("UpperArm".to_string()),
            inverse_bind: TransformMatrix::IDENTITY,
        }],
        weights: vec![vec![SkinWeight {
            bone: 0,
            weight: 1.0,
        }]],
    };
    let mesh = single_vertex_mesh(Some(skin), TransformMatrix::IDENTITY);
    let posed = HashMap::from([("UpperArm".to_string(), translation(0.0, 0.0, 5.0))]);
    let skinned = skin_mesh_vertices(&mesh, &posed);

    assert_eq!(skinned.positions[0], Position::new(1.0, 0.0, 5.0));
    assert_eq!(skinned.normals[0], Direction::new(1.0, 0.0, 0.0));

    let unskinned = Mesh {
        skin: None,
        world: translation(0.0, 2.0, 0.0),
        ..mesh
    };
    let plain = skin_mesh_vertices(&unskinned, &posed);

    assert_eq!(plain.positions[0], Position::new(1.0, 2.0, 0.0));
}

#[test]
fn skinning_uses_supplied_morphed_normals() {
    let mesh = single_vertex_mesh(None, TransformMatrix::IDENTITY);
    let posed = HashMap::new();
    let skinned = skin_mesh_positions_and_normals(
        &mesh,
        &mesh.geometry.positions,
        &[Direction::new(0.0, 1.0, 0.0)],
        &posed,
    );

    assert_eq!(skinned.normals[0], Direction::new(0.0, 1.0, 0.0));
}
