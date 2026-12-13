//! Scene node tests.

use super::*;

#[test]
fn parses_a_scene_node() {
    let bytes = build_nif(Spec {
        body: &node_body(),
        ..Spec::default()
    });
    let nif = Nif::from_bytes(bytes).expect("nif");
    let node = nif
        .parse_node(nif.blocks()[0])
        .expect("parse")
        .expect("node");

    assert_eq!(node.name.as_deref(), Some("Root"));
    assert!(node.extra_data.is_empty());
    assert_eq!(node.controller, None);
    assert_eq!(node.flags, 0x0008_000e);
    assert_eq!(node.translation, [1.0, 2.0, 3.0]);
    assert_eq!(node.rotation[0], [1.0, 0.0, 0.0]);
    assert_eq!(node.rotation[1], [0.0, 1.0, 0.0]);
    assert_eq!(node.rotation[2], [0.0, 0.0, 1.0]);
    assert_eq!(node.scale, 2.0);
    assert!(node.properties.is_empty());
    assert_eq!(node.collision, None);
    assert_eq!(node.children, [0]);
    assert!(node.effects.is_empty());
}
