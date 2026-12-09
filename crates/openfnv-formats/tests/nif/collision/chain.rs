use openfnv_formats::nif::{BlockId, CollisionShape, Vector3};

use super::{add_fixture, add_target, assert_close, parse, parse_single, translated};
use crate::support::{
    BodyFixture, NifBuilder, TestTransform, add_collision_object, body_body, box_shape_body,
    mopp_body, sphere_shape_body,
};

#[test]
fn walks_the_collision_object_to_rigid_body_to_shape_chain() {
    let mut builder = NifBuilder::new();
    let shape = builder.add("bhkBoxShape", box_shape_body([1.0, 2.0, 3.0]));
    let fixture = BodyFixture {
        translation: [1.0, 0.0, 0.0],
        ..BodyFixture::default()
    };
    let body = builder.add("bhkRigidBodyT", body_body(&fixture, shape));

    let target = add_target(&mut builder, translated(2.0, 0.0, 0.0), &[]);
    let object = add_collision_object(&mut builder, target, body);

    let root_transform = TestTransform {
        scale: 2.0,
        ..translated(10.0, 0.0, 0.0)
    };
    let root = add_target(&mut builder, root_transform, &[target]);

    let collision = parse(builder, &[root]);
    let CollisionShape::Cuboid { half_extents } = &collision.bodies[0].shape else {
        panic!("expected a cuboid");
    };

    assert_eq!(collision.bodies.len(), 1);
    assert_eq!(
        collision.bodies[0].collision_object,
        BlockId::from_raw(object)
    );
    assert_eq!(collision.bodies[0].body, BlockId::from_raw(body));
    assert_eq!(collision.bodies[0].target, Some(BlockId::from_raw(target)));
    assert_close(collision.bodies[0].transform.translation.x, 16.0);
    assert_close(collision.bodies[0].transform.scale, 2.0);
    assert_eq!(*half_extents, Vector3::new(1.0, 2.0, 3.0));
}

#[test]
fn plain_rigid_body_ignores_its_stored_offset() {
    let mut builder = NifBuilder::new();
    let shape = builder.add("bhkSphereShape", sphere_shape_body(0.5));
    let fixture = BodyFixture {
        translation: [50.0, 0.0, 0.0],
        ..BodyFixture::default()
    };
    let body = builder.add("bhkRigidBody", body_body(&fixture, shape));

    let target = add_target(&mut builder, translated(4.0, 0.0, 0.0), &[]);
    add_collision_object(&mut builder, target, body);

    let collision = parse(builder, &[target]);

    assert_close(collision.bodies[0].transform.translation.x, 4.0);
}

#[test]
fn unwraps_a_mopp_tree_shape() {
    let mut builder = NifBuilder::new();
    let child = builder.add("bhkBoxShape", box_shape_body([1.0, 1.0, 1.0]));
    let wrapper = builder.add("bhkMoppBvTreeShape", mopp_body(child));
    let target = add_fixture(
        &mut builder,
        &BodyFixture::default(),
        "bhkMoppBvTreeShape",
        mopp_body(wrapper),
    );

    let collision = parse_single(builder, target);
    assert!(matches!(
        collision.bodies[0].shape,
        CollisionShape::Cuboid { .. }
    ));
}

#[test]
fn decodes_the_havok_filter_fields() {
    let mut builder = NifBuilder::new();
    let raw = 1 | (3 << 8) | (0xbeef << 16);
    let fixture = BodyFixture {
        filter: raw,
        ..BodyFixture::default()
    };
    let target = add_fixture(
        &mut builder,
        &fixture,
        "bhkSphereShape",
        sphere_shape_body(0.5),
    );

    let collision = parse_single(builder, target);
    let filter = collision.bodies[0].filter;

    assert_eq!(filter.layer(), 1);
    assert_eq!(filter.part(), 3);
    assert_eq!(filter.group(), 0xbeef);
    assert!(!filter.no_collision());
}
