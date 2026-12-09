//! Synthetic collision-chain tests.

mod chain;
mod shapes;
mod skip;

use openfnv_formats::nif::{CollisionShape, NifCollision, NifFile};

use crate::support::{
    BodyFixture, NifBuilder, TestTransform, add_collision_object, add_named_node, add_node,
    body_body,
};

/// Parses a completed fixture and returns its collision.
pub(crate) fn parse(builder: NifBuilder, roots: &[u32]) -> NifCollision {
    let file = NifFile::parse(builder.build(roots)).expect("fixture NIF should parse");

    file.collision().expect("collision should parse")
}

/// Builds a body whose target has an identity world transform.
pub(crate) fn parse_one(
    mut builder: NifBuilder,
    type_name: &str,
    shape_body: Vec<u8>,
) -> (NifCollision, CollisionShape) {
    let shape = builder.add(type_name, shape_body);
    let body = builder.add("bhkRigidBody", body_body(&BodyFixture::default(), shape));
    let target = add_node(&mut builder, &[], &[]);
    add_collision_object(&mut builder, target, body);

    let collision = parse_single(builder, target);
    let shape = collision.bodies[0].shape.clone();

    (collision, shape)
}

/// Parses a fixture with one target root.
pub(crate) fn parse_target(builder: NifBuilder, target: u32) -> NifCollision {
    parse(builder, &[target])
}

/// Parses a fixture and requires that it exported no bodies.
pub(crate) fn parse_empty(builder: NifBuilder, target: u32) -> NifCollision {
    let collision = parse_target(builder, target);
    assert!(
        collision.bodies.is_empty(),
        "fixture should export no bodies"
    );

    collision
}

/// Parses a fixture and requires exactly one exported body.
pub(crate) fn parse_single(builder: NifBuilder, target: u32) -> NifCollision {
    let collision = parse_target(builder, target);
    assert_eq!(collision.bodies.len(), 1, "fixture should export one body");

    collision
}

/// Adds a shape, body, and target node, returning the target and body.
pub(crate) fn add_body_target(
    builder: &mut NifBuilder,
    fixture: &BodyFixture,
    type_name: &str,
    shape_body: Vec<u8>,
) -> (u32, u32) {
    let shape = builder.add(type_name, shape_body);
    let body = builder.add("bhkRigidBody", body_body(fixture, shape));
    let target = add_node(builder, &[], &[]);

    (target, body)
}

/// Adds a shape, body, target node, and active collision object.
pub(crate) fn add_fixture(
    builder: &mut NifBuilder,
    fixture: &BodyFixture,
    type_name: &str,
    shape_body: Vec<u8>,
) -> u32 {
    let (target, body) = add_body_target(builder, fixture, type_name, shape_body);
    add_collision_object(builder, target, body);

    target
}

/// Adds a target node with a translation.
pub(crate) fn add_target(
    builder: &mut NifBuilder,
    transform: TestTransform,
    children: &[u32],
) -> u32 {
    add_named_node(builder, None, &transform, children, &[])
}

/// Builds an identity transform with a translation.
pub(crate) fn translated(x: f32, y: f32, z: f32) -> TestTransform {
    TestTransform {
        translation: [x, y, z],
        ..TestTransform::default()
    }
}

/// Asserts that two floats are close enough for a fixture comparison.
pub(crate) fn assert_close(left: f32, right: f32) {
    assert!(
        (left - right).abs() < 0.000_1,
        "expected {left} to equal {right}"
    );
}
