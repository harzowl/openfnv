//! Bevy mesh construction from named vector buffers.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, Mesh, MeshVertexAttribute, PrimitiveTopology};
use bevy::prelude::*;

/// Creates an empty triangle-list mesh with default render asset usages.
///
/// Extracted scene meshes, sky quads and generated precipitation geometry share
/// the same primitive topology and usage flags.
pub(crate) fn triangle_list_mesh() -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
}

/// Inserts a three-component vertex attribute from Bevy-space vectors.
pub(crate) fn insert_vec3_attribute(
    mesh: &mut Mesh,
    attribute: MeshVertexAttribute,
    values: &[Vec3],
) {
    let data: Vec<[f32; 3]> = values
        .iter()
        .map(|value| [value.x, value.y, value.z])
        .collect();

    mesh.insert_attribute(attribute, data);
}

/// Inserts a two-component vertex attribute from Bevy-space vectors.
pub(crate) fn insert_vec2_attribute(
    mesh: &mut Mesh,
    attribute: MeshVertexAttribute,
    values: &[Vec2],
) {
    let data: Vec<[f32; 2]> = values.iter().map(|value| [value.x, value.y]).collect();

    mesh.insert_attribute(attribute, data);
}

/// Inserts a four-component vertex attribute from Bevy-space vectors.
pub(crate) fn insert_vec4_attribute(
    mesh: &mut Mesh,
    attribute: MeshVertexAttribute,
    values: &[Vec4],
) {
    let data: Vec<[f32; 4]> = values
        .iter()
        .map(|value| [value.x, value.y, value.z, value.w])
        .collect();

    mesh.insert_attribute(attribute, data);
}

/// Builds a triangle-list mesh from position, normal, UV and colour buffers.
pub(crate) fn triangle_mesh(
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    uvs: Vec<Vec2>,
    colors: Vec<Vec4>,
    indices: &[u32],
) -> Mesh {
    let mut mesh = triangle_list_mesh();
    insert_vec3_attribute(&mut mesh, Mesh::ATTRIBUTE_POSITION, &positions);
    insert_vec3_attribute(&mut mesh, Mesh::ATTRIBUTE_NORMAL, &normals);
    insert_vec2_attribute(&mut mesh, Mesh::ATTRIBUTE_UV_0, &uvs);
    insert_vec4_attribute(&mut mesh, Mesh::ATTRIBUTE_COLOR, &colors);
    mesh.insert_indices(Indices::U32(indices.to_vec()));

    mesh
}
