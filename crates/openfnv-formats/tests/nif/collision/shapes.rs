use openfnv_formats::nif::{CollisionPart, CollisionShape, Vector3};

use super::{assert_close, parse_one};
use crate::support::{
    NifBuilder, box_shape_body, capsule_shape_body, convex_list_shape_body, convex_vertices_body,
    cylinder_shape_body, list_shape_body, mopp_body, packed_data_body, packed_shape_body,
    quad_fixture, sphere_shape_body, strip_data_body, strip_shape_body, transform_shape_body,
};

#[test]
fn reads_box_sphere_capsule_and_cylinder_primitives() {
    let (_, shape) = parse_one(
        NifBuilder::new(),
        "bhkBoxShape",
        box_shape_body([2.0, 3.0, 4.0]),
    );
    let CollisionShape::Cuboid { half_extents } = shape else {
        panic!("expected a cuboid");
    };
    assert_eq!(half_extents, Vector3::new(2.0, 3.0, 4.0));

    let (_, shape) = parse_one(NifBuilder::new(), "bhkSphereShape", sphere_shape_body(1.5));
    let CollisionShape::Sphere { radius } = shape else {
        panic!("expected a sphere");
    };
    assert_close(radius, 1.5);

    let (_, shape) = parse_one(
        NifBuilder::new(),
        "bhkCapsuleShape",
        capsule_shape_body([0.0, -1.0, 0.0], [0.0, 1.0, 0.0], 0.25),
    );
    let CollisionShape::Capsule {
        first,
        second,
        radius,
    } = shape
    else {
        panic!("expected a capsule");
    };
    assert_eq!(first, Vector3::new(0.0, -1.0, 0.0));
    assert_eq!(second, Vector3::new(0.0, 1.0, 0.0));
    assert_close(radius, 0.25);

    let (_, shape) = parse_one(
        NifBuilder::new(),
        "bhkCylinderShape",
        cylinder_shape_body([1.0, 0.0, 0.0], [1.0, 0.0, 2.0], 0.75),
    );
    let CollisionShape::Cylinder {
        first,
        second,
        radius,
    } = shape
    else {
        panic!("expected a cylinder");
    };
    assert_eq!(first, Vector3::new(1.0, 0.0, 0.0));
    assert_eq!(second, Vector3::new(1.0, 0.0, 2.0));
    assert_close(radius, 0.75);
}

#[test]
fn reads_convex_vertices_as_a_hull() {
    let vertices = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let (_, shape) = parse_one(
        NifBuilder::new(),
        "bhkConvexVerticesShape",
        convex_vertices_body(&vertices),
    );

    let CollisionShape::ConvexHull { vertices: hull } = shape else {
        panic!("expected a convex hull");
    };
    assert_eq!(hull.len(), 3);
    assert_eq!(hull[1], Vector3::new(1.0, 0.0, 0.0));
}

#[test]
fn reads_packed_triangles_through_a_mopp_wrapper() {
    let mut builder = NifBuilder::new();
    let vertices = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]];
    let triangles = [[0, 1, 2]];
    let data = builder.add(
        "hkPackedNiTriStripsData",
        packed_data_body(&vertices, &triangles),
    );
    let packed = builder.add(
        "bhkPackedNiTriStripsShape",
        packed_shape_body(data, [1.0, 1.0, 1.0]),
    );
    let wrapper = builder.add("bhkMoppBvTreeShape", mopp_body(packed));

    let (_, shape) = parse_one(builder, "bhkMoppBvTreeShape", mopp_body(wrapper));

    let CollisionShape::Trimesh {
        vertices,
        triangles,
    } = shape
    else {
        panic!("expected a trimesh");
    };
    assert_eq!(vertices.len(), 3);
    assert_eq!(triangles.len(), 1);
    assert_eq!(triangles[0].a, 0);
    assert_eq!(triangles[0].b, 1);
    assert_eq!(triangles[0].c, 2);
}

#[test]
fn expands_strip_triangles() {
    let mut builder = NifBuilder::new();
    let data = builder.add(
        "NiTriStripsData",
        strip_data_body(&quad_fixture(), &[vec![0, 1, 2, 3]]),
    );
    let shape_body = strip_shape_body(&[data], &[1]);

    let (_, shape) = parse_one(builder, "bhkNiTriStripsShape", shape_body);

    let CollisionShape::Trimesh {
        vertices,
        triangles,
    } = shape
    else {
        panic!("expected a trimesh");
    };
    assert_eq!(vertices.len(), 4);
    assert_eq!(triangles.len(), 2);
    assert_eq!(triangles[0].a, 0);
    assert_eq!(triangles[1].b, 3);
}

#[test]
fn flattens_list_shapes_into_parts() {
    let mut builder = NifBuilder::new();
    let list = two_shape_list(&mut builder);

    let (_, shape) = parse_one(builder, "bhkListShape", list);
    let parts = compound_parts(shape);

    assert_box_and_sphere(&parts);
}

#[test]
fn flattens_convex_list_shapes_into_parts() {
    let mut builder = NifBuilder::new();
    let first = builder.add(
        "bhkConvexVerticesShape",
        convex_vertices_body(&[[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]),
    );
    let second = builder.add("bhkSphereShape", sphere_shape_body(0.5));
    let list = convex_list_shape_body(&[first, second]);

    let (_, shape) = parse_one(builder, "bhkConvexListShape", list);
    let _parts = compound_parts(shape);
}

#[test]
fn composes_transform_shape_offsets_through_a_list() {
    let mut builder = NifBuilder::new();
    let list_body = two_shape_list(&mut builder);
    let list = builder.add("bhkListShape", list_body);
    let transform = transform_shape_body(list, [5.0, 0.0, 0.0]);

    let (_, shape) = parse_one(builder, "bhkTransformShape", transform);
    let parts = compound_parts(shape);

    assert_close(parts[0].transform.translation.x, 5.0);
    assert_close(parts[1].transform.translation.x, 5.0);
    assert_box_and_sphere(&parts);
}

/// Builds a list body with a box and a sphere.
fn two_shape_list(builder: &mut NifBuilder) -> Vec<u8> {
    let box_shape = builder.add("bhkBoxShape", box_shape_body([1.0, 1.0, 1.0]));
    let sphere_shape = builder.add("bhkSphereShape", sphere_shape_body(0.5));

    list_shape_body(&[box_shape, sphere_shape])
}

/// Splits a two-part compound shape.
fn compound_parts(shape: CollisionShape) -> Vec<CollisionPart> {
    let CollisionShape::Compound { parts } = shape else {
        panic!("expected a compound");
    };
    assert_eq!(parts.len(), 2);

    parts
}

/// Asserts that a two-part compound keeps the list order.
fn assert_box_and_sphere(parts: &[CollisionPart]) {
    assert!(matches!(parts[0].shape, CollisionShape::Cuboid { .. }));
    assert!(matches!(parts[1].shape, CollisionShape::Sphere { .. }));
}
