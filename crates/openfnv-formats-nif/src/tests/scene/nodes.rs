//! Scene node tests.

use super::super::*;
use openfnv_core::{Extents, Offset, Position, RotationRow};

#[test]
fn parses_a_scene_node() {
    let bytes = build_nif(Spec {
        body: &node_body(0),
        ..Spec::default()
    });
    let nif = Nif::from_bytes(bytes).expect("nif");
    let node = nif
        .parse_node(nif.blocks()[0])
        .expect("parse")
        .expect("node");

    assert_eq!(node.object.name.as_deref(), Some("Root"));
    assert!(node.object.extra_data.is_empty());
    assert_eq!(node.object.controller, None);
    assert_eq!(node.object.flags.raw(), 0x0008_000e);
    assert_eq!(node.object.translation, Offset::new(1.0, 2.0, 3.0));
    assert_eq!(
        node.object.rotation.first_row,
        RotationRow::new(1.0, 0.0, 0.0)
    );
    assert_eq!(
        node.object.rotation.second_row,
        RotationRow::new(0.0, 1.0, 0.0)
    );
    assert_eq!(
        node.object.rotation.third_row,
        RotationRow::new(0.0, 0.0, 1.0)
    );
    assert_eq!(node.object.scale.value(), 2.0);
    assert!(node.object.properties.is_empty());
    assert_eq!(node.object.collision, None);
    assert_eq!(node.children, [0]);
    assert!(node.effects.is_empty());
}

fn bound_node_body() -> Vec<u8> {
    let mut node = Vec::new();

    push_u32(&mut node, 0);
    push_u32(&mut node, 1);
    push_u32(&mut node, 1);
    push_u32(&mut node, u32::MAX);
    push_u32(&mut node, 0);

    for value in [0.0f32; 3] {
        push_f32(&mut node, value);
    }

    for value in [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] {
        push_f32(&mut node, value);
    }

    push_f32(&mut node, 1.0);
    push_u32(&mut node, 0);
    push_u32(&mut node, u32::MAX);
    push_u32(&mut node, 0);
    push_u32(&mut node, 0);

    node
}

fn bound_extra_body() -> Vec<u8> {
    let mut bound = Vec::new();

    push_u32(&mut bound, 1);

    for value in [0.0f32, 0.0, 66.0, 23.0, 17.5, 66.0] {
        push_f32(&mut bound, value);
    }

    bound
}

#[test]
fn reads_a_root_nodes_bound_extra_data() {
    let node = bound_node_body();
    let bound = bound_extra_body();
    let bytes = multi_nif(&[b"NiNode\0", b"BSBound\0"], &[0, 1], &[&node, &bound], 0);
    let nif = Nif::from_bytes(bytes).expect("nif");
    let bound = nif.bound().expect("bound");

    assert_eq!(bound.center, Position::from_xz(0.0, 66.0));
    assert_eq!(bound.half_extents, Extents::new(23.0, 17.5, 66.0));
    assert_eq!(nif.bound().map(|value| value.center), Some(bound.center));
}

#[test]
fn skips_padded_null_child_references_in_scene_nodes() {
    let identity = [[1.0f32, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let mut root = Vec::new();
    av_object_prefix_rotated(&mut root, identity);
    push_u32(&mut root, 2);
    push_u32(&mut root, 1);
    push_u32(&mut root, u32::MAX);
    push_u32(&mut root, 0);

    let mut child = Vec::new();
    av_object_prefix_rotated(&mut child, identity);
    push_u32(&mut child, 0);
    push_u32(&mut child, 0);

    let bytes = multi_nif(&[b"NiNode\0", b"NiNode\0"], &[0, 1], &[&root, &child], 0);
    let nif = Nif::from_bytes(bytes).expect("nif");
    let parsed = nif
        .parse_node(nif.blocks()[0])
        .expect("parse")
        .expect("node");

    assert_eq!(parsed.children, [1]);
}
