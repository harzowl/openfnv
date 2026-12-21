//! Shape block tests.

use super::super::*;

#[test]
fn parses_a_shape() {
    let nif = one_block(b"NiTriStrips\0", &shape_body(0));
    let shape = nif
        .parse_shape(nif.blocks()[0])
        .expect("parse")
        .expect("shape");

    assert!(shape.materials.is_empty());
    assert_eq!(shape.data, Some(0));
    assert_eq!(shape.skin, None);
    assert_eq!(shape.state.active_material, 0);
    assert!(!shape.state.needs_update);
}

#[test]
fn ignores_other_blocks() {
    let nif = one_block(b"NiNode\0", &[]);

    assert!(nif.parse_shape(nif.blocks()[0]).expect("parse").is_none());
}
