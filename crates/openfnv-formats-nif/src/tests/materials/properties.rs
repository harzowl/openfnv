//! State property tests.

use super::super::*;

fn alpha_body(flags: u16, threshold: u8) -> Vec<u8> {
    let mut body = Vec::new();

    object_prefix(&mut body);
    push_u16(&mut body, flags);
    body.push(threshold);

    body
}

fn stencil_body(flags: u16, reference: u32, mask: u32) -> Vec<u8> {
    let mut body = Vec::new();

    object_prefix(&mut body);
    push_u16(&mut body, flags);
    push_u32(&mut body, reference);
    push_u32(&mut body, mask);

    body
}

fn flag_body(flags: u16) -> Vec<u8> {
    let mut body = Vec::new();

    object_prefix(&mut body);
    push_u16(&mut body, flags);

    body
}

#[test]
fn parses_alpha_state() {
    let flags = 0x0001 | (6 << 1) | (7 << 5) | 0x0200 | (3 << 10) | 0x2000;
    let nif = one_block(b"NiAlphaProperty\0", &alpha_body(flags, 128));
    let Some(crate::Property::Alpha { alpha }) =
        nif.parse_property(nif.blocks()[0]).expect("parse")
    else {
        panic!("alpha");
    };

    assert_eq!(alpha.flags, flags);
    assert_eq!(alpha.threshold, 128);
    assert!(alpha.blending());
    assert!(alpha.alpha_test());
    assert!(alpha.no_sort());
    assert_eq!(alpha.source_blend(), 6);
    assert_eq!(alpha.destination_blend(), 7);
    assert_eq!(alpha.test_function(), 3);
}

#[test]
fn parses_stencil_state() {
    let flags = 0x0001 | (2 << 10);
    let nif = one_block(b"NiStencilProperty\0", &stencil_body(flags, 5, 0xff));
    let Some(crate::Property::Stencil { stencil }) =
        nif.parse_property(nif.blocks()[0]).expect("parse")
    else {
        panic!("stencil");
    };

    assert!(stencil.enabled());
    assert_eq!(stencil.draw_mode(), 2);
    assert_eq!(stencil.reference, 5);
    assert_eq!(stencil.mask, 0xff);
}

#[test]
fn parses_depth_state() {
    let flags = 0x0001 | 0x0002 | (4 << 2);
    let nif = one_block(b"NiZBufferProperty\0", &flag_body(flags));
    let Some(crate::Property::ZBuffer { zbuffer }) =
        nif.parse_property(nif.blocks()[0]).expect("parse")
    else {
        panic!("zbuffer");
    };

    assert!(zbuffer.test());
    assert!(zbuffer.write());
    assert_eq!(zbuffer.test_function(), 4);
}

#[test]
fn parses_shade_and_specular_state() {
    let shade = one_block(b"NiShadeProperty\0", &flag_body(1));
    let Some(crate::Property::Shade { shade: value }) =
        shade.parse_property(shade.blocks()[0]).expect("parse")
    else {
        panic!("shade");
    };

    assert!(value.smooth());

    let specular = one_block(b"NiSpecularProperty\0", &flag_body(1));
    let Some(crate::Property::Specular { specular: value }) = specular
        .parse_property(specular.blocks()[0])
        .expect("parse")
    else {
        panic!("specular");
    };

    assert!(value.enabled());
}

#[test]
fn ignores_other_blocks() {
    let nif = one_block(b"NiNode\0", &[]);

    assert!(
        nif.parse_property(nif.blocks()[0])
            .expect("parse")
            .is_none()
    );
}
