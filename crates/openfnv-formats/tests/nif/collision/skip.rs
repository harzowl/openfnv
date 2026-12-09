use openfnv_formats::nif::collision::{CollisionWarning, SkipReason};

use super::{add_body_target, add_fixture, parse_empty};
use crate::support::{
    BodyFixture, NifBuilder, add_collision_object, add_inactive_collision_object, add_node,
    add_phantom_object, box_shape_body, sphere_shape_body,
};

#[test]
fn skips_phantom_collision_objects() {
    let mut builder = NifBuilder::new();
    let (target, body) = add_body_target(
        &mut builder,
        &BodyFixture::default(),
        "bhkBoxShape",
        box_shape_body([1.0, 1.0, 1.0]),
    );
    add_phantom_object(&mut builder, "bhkPCollisionObject", target, body);
    add_phantom_object(&mut builder, "bhkSPCollisionObject", target, body);

    let _collision = parse_empty(builder, target);
}

#[test]
fn skips_a_phantom_body_under_a_regular_collision_object() {
    let mut builder = NifBuilder::new();
    let phantom = builder.add("bhkSimpleShapePhantom", vec![0u8; 64]);
    let target = add_node(&mut builder, &[], &[]);
    add_collision_object(&mut builder, target, phantom);

    let collision = parse_empty(builder, target);
    assert!(has_body_reason(&collision.warnings, SkipReason::Phantom));
}

#[test]
fn skips_an_unsupported_shape() {
    let mut builder = NifBuilder::new();
    let target = add_fixture(
        &mut builder,
        &BodyFixture::default(),
        "bhkPlaneShape",
        vec![0u8; 64],
    );

    let collision = parse_empty(builder, target);
    assert!(collision.warnings.iter().any(|warning| matches!(
        warning,
        CollisionWarning::SkippedShape { type_name, reason, .. }
            if type_name == "bhkPlaneShape" && *reason == SkipReason::Unsupported
    )));
}

#[test]
fn skips_dynamic_clutter() {
    let mut builder = NifBuilder::new();
    let fixture = BodyFixture {
        filter: 4,
        mass: 10.0,
        motion: 1,
        ..BodyFixture::default()
    };
    let target = add_fixture(
        &mut builder,
        &fixture,
        "bhkBoxShape",
        box_shape_body([1.0, 1.0, 1.0]),
    );

    let collision = parse_empty(builder, target);
    assert!(has_body_reason(&collision.warnings, SkipReason::Dynamic));
}

#[test]
fn skips_a_non_world_layer() {
    let mut builder = NifBuilder::new();
    let fixture = BodyFixture {
        filter: 12,
        ..BodyFixture::default()
    };
    let target = add_fixture(
        &mut builder,
        &fixture,
        "bhkSphereShape",
        sphere_shape_body(1.0),
    );

    let collision = parse_empty(builder, target);
    assert!(has_body_reason(
        &collision.warnings,
        SkipReason::NonWorldLayer
    ));
}

#[test]
fn skips_an_inactive_collision_object() {
    let mut builder = NifBuilder::new();
    let (target, body) = add_body_target(
        &mut builder,
        &BodyFixture::default(),
        "bhkSphereShape",
        sphere_shape_body(0.5),
    );
    add_inactive_collision_object(&mut builder, target, body);

    let collision = parse_empty(builder, target);
    assert!(collision.warnings.iter().any(|warning| matches!(
        warning,
        CollisionWarning::SkippedObject { reason, .. } if *reason == SkipReason::Inactive
    )));
}

fn has_body_reason(warnings: &[CollisionWarning], reason: SkipReason) -> bool {
    warnings.iter().any(|warning| {
        matches!(
            warning,
            CollisionWarning::SkippedBody { reason: found, .. } if *found == reason
        )
    })
}
