//! Scene node tests.

use super::*;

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
    assert_eq!(node.object.flags, 0x0008_000e);
    assert_eq!(node.object.translation, [1.0, 2.0, 3.0]);
    assert_eq!(node.object.rotation[0], [1.0, 0.0, 0.0]);
    assert_eq!(node.object.rotation[1], [0.0, 1.0, 0.0]);
    assert_eq!(node.object.rotation[2], [0.0, 0.0, 1.0]);
    assert_eq!(node.object.scale, 2.0);
    assert!(node.object.properties.is_empty());
    assert_eq!(node.object.collision, None);
    assert_eq!(node.children, [0]);
    assert!(node.effects.is_empty());
}
