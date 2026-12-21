//! Block-type taxonomy tests.

use std::collections::HashSet;

use crate::BlockKind;

use super::*;

#[test]
fn every_block_kind_round_trips_its_stored_name() {
    let mut unique = HashSet::new();

    for &kind in BlockKind::ALL {
        assert!(
            unique.insert(kind.as_str()),
            "duplicate {:?}",
            kind.as_str()
        );
        assert_eq!(BlockKind::from_name(kind.as_str()), Some(kind));
        assert_eq!(kind.to_string(), kind.as_str());
    }

    assert_eq!(BlockKind::ALL.len(), BlockKind::NAMES.len());

    for (kind, name) in BlockKind::ALL.iter().zip(BlockKind::NAMES) {
        assert_eq!(kind.as_str(), *name);
    }
}

#[test]
fn unknown_block_names_stay_unclassified() {
    assert_eq!(BlockKind::from_name("NiNotARealBlock"), None);
    assert_eq!(BlockKind::from_name(""), None);
}

#[test]
fn block_kind_classifies_node_shape_and_geometry_families() {
    let node = BlockKind::Node;
    let fade = BlockKind::FadeNode;
    let shape = BlockKind::TriShape;
    let triangle = BlockKind::TriShapeData;
    let strips = BlockKind::TriStripsData;

    assert!(node.is_node());
    assert!(fade.is_node() && fade.root_ignores_rotation());
    assert!(shape.is_shape());
    assert_eq!(triangle.geometry_strips(), Some(false));
    assert_eq!(strips.geometry_strips(), Some(true));
    assert_eq!(BlockKind::Node.geometry_strips(), None);
    assert!(BlockKind::ParticleSystem.is_particle_system());
    assert!(BlockKind::MeshParticleSystem.is_particle_system());
}

#[test]
fn known_and_unknown_block_kinds_are_distinct() {
    let known = one_block(b"NiNode\0", &[]);
    let unknown = one_block(b"NiNotARealBlock\0", &[]);

    assert_eq!(known.block_kind(known.blocks()[0]), Some(BlockKind::Node));
    assert_eq!(unknown.block_kind(unknown.blocks()[0]), None);
    assert_eq!(
        unknown.block_type(unknown.blocks()[0]),
        Some("NiNotARealBlock")
    );
    assert!(
        unknown
            .parse_node(unknown.blocks()[0])
            .expect("parse")
            .is_none()
    );
}
