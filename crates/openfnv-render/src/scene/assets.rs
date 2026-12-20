//! Bevy asset conversion from extracted scene data.

use openfnv_core::{Direction, Offset, Position, Rgba};

use crate::Vertex;
use crate::material::RenderMaterial;
use crate::material::world::{CoverageMode, WorldAlphaPolicy, WorldMaterial};
use crate::scene::world::{SceneMesh, TerrainSurface};
use crate::state::{BlendMode, Compare, CullMode, ShaderModel};
use crate::terrain::material::{
    ATTRIBUTE_TERRAIN_WEIGHTS_0, ATTRIBUTE_TERRAIN_WEIGHTS_1, ATTRIBUTE_TERRAIN_WEIGHTS_2,
    ATTRIBUTE_TERRAIN_WEIGHTS_3,
};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use bevy::pbr::StandardMaterial;
use bevy::prelude::*;
use bevy::render::render_resource::Face;

pub(crate) use super::textures::{
    ActorTextureCache, is_eye_mesh, load_actor_texture_handle, load_texture_handle,
    resolve_actor_texture_path, tint_material,
};
pub use super::textures::{image_from_bytes, image_from_shared_bytes};
pub(crate) use super::textures::{image_from_dds, image_from_dds_linear};

/// Builds one Bevy mesh from extracted vertices.
///
/// Returns `None` when the mesh has no vertices or no triangles.
pub(crate) fn mesh_from_scene(scene: &SceneMesh) -> Option<Mesh> {
    let mut mesh = mesh_from_vertices(&scene.vertices, &scene.indices, |color| color)?;

    if let Some(terrain) = &scene.terrain {
        let vertex_count = scene.vertices.len();

        mesh.insert_attribute(
            ATTRIBUTE_TERRAIN_WEIGHTS_0,
            terrain_weight_channel(terrain, vertex_count, 0),
        );
        mesh.insert_attribute(
            ATTRIBUTE_TERRAIN_WEIGHTS_1,
            terrain_weight_channel(terrain, vertex_count, 4),
        );
        mesh.insert_attribute(
            ATTRIBUTE_TERRAIN_WEIGHTS_2,
            terrain_weight_channel(terrain, vertex_count, 8),
        );
        mesh.insert_attribute(
            ATTRIBUTE_TERRAIN_WEIGHTS_3,
            terrain_weight_channel(terrain, vertex_count, 12),
        );
    }

    Some(mesh)
}

/// Packs one four-layer terrain weight channel for every vertex.
fn terrain_weight_channel(
    terrain: &TerrainSurface,
    vertex_count: usize,
    offset: usize,
) -> Vec<[f32; 4]> {
    let layer_count = terrain.layers.len();

    (0..vertex_count)
        .map(|vertex| {
            let mut values = [0.0f32; 4];

            for (component, value) in values.iter_mut().enumerate() {
                let layer = offset + component;

                if layer < layer_count {
                    *value = terrain
                        .weights
                        .get(vertex * layer_count + layer)
                        .copied()
                        .unwrap_or(0.0);
                }
            }

            values
        })
        .collect()
}

/// Builds one Bevy mesh from world-space vertices and triangle indices.
///
/// `color` rewrites each vertex colour, letting the sky bake a palette or drop
/// a mask channel the host cannot use. Returns `None` when the mesh has no
/// vertices or no triangles.
pub(crate) fn mesh_from_vertices(
    vertices: &[Vertex],
    indices: &[u32],
    color: impl Fn(Rgba) -> Rgba,
) -> Option<Mesh> {
    if vertices.is_empty() || indices.is_empty() {
        return None;
    }

    let positions: Vec<[f32; 3]> = vertices
        .iter()
        .map(|vertex| to_bevy(vertex.position))
        .collect();
    let normals: Vec<[f32; 3]> = vertices
        .iter()
        .map(|vertex| to_bevy_direction(vertex.normal))
        .collect();
    let uvs: Vec<[f32; 2]> = vertices
        .iter()
        .map(|vertex| [vertex.uv.x, vertex.uv.y])
        .collect();
    let colors: Vec<[f32; 4]> = vertices
        .iter()
        .map(|vertex| color(vertex.color))
        .map(|value| [value.red, value.green, value.blue, value.alpha])
        .collect();

    Some(triangle_mesh(positions, normals, uvs, colors, indices))
}

/// Builds a triangle-list mesh from position, normal, UV and colour buffers.
pub(crate) fn triangle_mesh(
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    indices: &[u32],
) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices.to_vec()));

    mesh
}

/// Builds an empty scene mesh carrying one NIF material for asset conversion.
pub(crate) fn source_scene_mesh(material: RenderMaterial, textured: bool) -> SceneMesh {
    SceneMesh {
        vertices: Vec::new(),
        indices: Vec::new(),
        material,
        texture: textured.then_some(0),
        terrain: None,
    }
}

/// Builds a world material from extracted render state.
///
/// Texture handles are passed separately so a prepared mesh can name its
/// texture by index before the images are uploaded. The returned material
/// starts with coverage off; the scene streamer applies the live renderer
/// setting before adding it to the assets.
pub(crate) fn material_from_scene(
    scene: &SceneMesh,
    textures: &[Option<Handle<Image>>],
) -> WorldMaterial {
    let state = &scene.material.state;
    let base_color = if scene.texture.is_none() && scene.material.has_texture_path() {
        let color = scene.material.missing_texture_color;

        Color::srgba_u8(color.red, color.green, color.blue, color.alpha)
    } else {
        Color::WHITE
    };
    let mut material = StandardMaterial {
        base_color,
        base_color_texture: scene.texture.and_then(|index| textures.get(index)?.clone()),
        unlit: matches!(state.shader, ShaderModel::Unlit),
        perceptual_roughness: 1.0,
        metallic: 0.0,
        reflectance: 0.0,
        cull_mode: cull_mode(&scene.material),
        double_sided: matches!(state.cull, CullMode::None),
        ..StandardMaterial::default()
    };
    material.alpha_mode = alpha_mode(&scene.material);

    let policy = WorldAlphaPolicy {
        blend: !matches!(scene.material.state.blend, BlendMode::Opaque),
        alpha_test: scene.material.state.alpha_test.map(|test| test.function),
        coverage: coverage_mode(&scene.material),
    };

    WorldMaterial::new(material, policy)
}

/// Maps NIF alpha state onto the inner standard material uniform.
///
/// An alpha test keeps `AlphaMode::Mask` so its cutoff reaches the shader.
/// `WorldMaterial` chooses the actual blend or mask pipeline from the NIF
/// flags; a tested, blended material keeps both the cutoff and the blend.
pub(crate) fn alpha_mode(material: &RenderMaterial) -> AlphaMode {
    if let Some(test) = material.state.alpha_test {
        return AlphaMode::Mask(f32::from(test.threshold) / 255.0);
    }

    if matches!(material.state.blend, BlendMode::Opaque) {
        AlphaMode::Opaque
    } else {
        AlphaMode::Blend
    }
}

/// Selects the retail alpha-to-coverage behavior for one material.
///
/// The retail path applies coverage to alpha-tested materials unless the NIF
/// sets `No_Transparency_Multisampling`. With coverage active, comparisons
/// that pass in the retail test draw coverage from fragment alpha, while the
/// remaining comparisons draw nothing.
pub(crate) fn coverage_mode(material: &RenderMaterial) -> CoverageMode {
    let Some(test) = material.state.alpha_test else {
        return CoverageMode::Off;
    };

    if material.no_transparency_multisampling {
        return CoverageMode::Off;
    }

    if coverage_passes(test.function) {
        CoverageMode::Alpha
    } else {
        CoverageMode::Discard
    }
}

/// Returns whether the retail alpha test passes under transparency multisampling.
fn coverage_passes(function: Compare) -> bool {
    matches!(
        function,
        Compare::Always | Compare::Greater | Compare::NotEqual | Compare::GreaterEqual
    )
}

/// Maps NIF cull state onto a Bevy face.
fn cull_mode(material: &RenderMaterial) -> Option<Face> {
    match material.state.cull {
        CullMode::None => None,
        CullMode::Back => Some(Face::Back),
        CullMode::Front => Some(Face::Front),
    }
}

/// Swaps game Z-up axes into Bevy's Y-up frame.
fn game_to_bevy(x: f32, y: f32, z: f32) -> [f32; 3] {
    [x, z, -y]
}

/// Swaps Bevy Y-up axes into the game's Z-up frame.
fn bevy_to_game(values: [f32; 3]) -> (f32, f32, f32) {
    (values[0], -values[2], values[1])
}

/// Converts a game-space point to Bevy's Y-up frame.
///
/// The axis swap matches the one the physics world applies to Rapier.
pub(crate) fn to_bevy(point: Position) -> [f32; 3] {
    game_to_bevy(point.x, point.y, point.z)
}

/// Converts a game-space offset to Bevy's Y-up frame.
pub(crate) fn to_bevy_offset(offset: Offset) -> [f32; 3] {
    game_to_bevy(offset.x, offset.y, offset.z)
}

/// Converts a game-space direction to Bevy's Y-up frame.
pub(crate) fn to_bevy_direction(direction: Direction) -> [f32; 3] {
    game_to_bevy(direction.x, direction.y, direction.z)
}

/// Converts a Bevy Y-up direction back to game-space axes.
pub(crate) fn from_bevy_direction(direction: [f32; 3]) -> Direction {
    let (x, y, z) = bevy_to_game(direction);

    Direction::new(x, y, z)
}
