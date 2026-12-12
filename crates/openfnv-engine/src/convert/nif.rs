//! NIF scenes to Bevy meshes, materials, and an entity tree.

use std::collections::BTreeSet;

use openfnv_formats::nif::{
    BlockId, Color as NifColor, MeshId, NifMesh, NifNode, NifScene, NifShape, Tangent, Vector2,
    Vector3,
};

use super::bevy_prelude::*;
use super::material::ConvertedMaterial;
use super::{
    AssetConversion, CachedMesh, MaterialCacheKey, MeshCacheKey, bounds_from_positions, to_bevy,
    to_bevy_transform,
};

/// One converted scene entity: a node, a shape, or both.
#[derive(Debug, Clone)]
pub struct ConvertedEntity {
    /// The NIF object name, kept for debugging.
    pub name: String,

    /// The local transform in Bevy space.
    pub transform: Transform,

    /// Render data when this entity is a shape.
    pub mesh: Option<ConvertedMesh>,

    /// Child entities in file order.
    pub children: Vec<ConvertedEntity>,
}

/// One converted shape's render data.
#[derive(Debug, Clone)]
pub struct ConvertedMesh {
    /// The shared GPU mesh.
    pub mesh: Handle<Mesh>,

    /// The shared material and its preserved surface state.
    pub material: ConvertedMaterial,

    /// Converted bounds in Bevy space.
    pub bounds: Aabb3d,
}

/// A NIF converted to an entity tree.
#[derive(Debug, Clone)]
pub struct ConvertedNif {
    /// Footer roots in file order.
    pub roots: Vec<ConvertedEntity>,
}

impl AssetConversion {
    /// Converts a NIF scene, reusing cached meshes, materials, and images.
    pub fn convert_nif(
        &mut self,
        path: &AssetPath,
        scene: &NifScene,
        source: &AssetSource,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
    ) -> ConvertedNif {
        let mut context = NifContext {
            conversion: self,
            path,
            scene,
            source,
            meshes,
            materials,
            images,
            visited: BTreeSet::new(),
        };
        let roots = scene
            .roots
            .iter()
            .filter_map(|root| context.entity(*root))
            .collect();

        ConvertedNif { roots }
    }

    /// Returns a cached mesh, building it on the first reference.
    fn mesh_handle(
        &mut self,
        key: MeshCacheKey,
        source: &NifMesh,
        normal_map: bool,
        meshes: &mut Assets<Mesh>,
    ) -> CachedMesh {
        if let Some(cached) = self.meshes.get(&key) {
            return cached.clone();
        }

        let (mesh, bounds) = tracing::debug_span!("build_mesh", model = %key.path)
            .in_scope(|| build_mesh(source, normal_map));
        let cached = CachedMesh {
            handle: meshes.add(mesh),
            bounds,
        };
        self.meshes.insert(key, cached.clone());

        cached
    }
}

/// Traversal state for one NIF conversion.
struct NifContext<'a> {
    /// Shared conversion caches.
    conversion: &'a mut AssetConversion,

    /// Asset path of the file being converted.
    path: &'a AssetPath,

    /// The scene being converted.
    scene: &'a NifScene,

    /// Source for textures referenced by materials.
    source: &'a AssetSource,

    /// Mesh assets.
    meshes: &'a mut Assets<Mesh>,

    /// Material assets.
    materials: &'a mut Assets<StandardMaterial>,

    /// Image assets.
    images: &'a mut Assets<Image>,

    /// Blocks already emitted, which stops cycles.
    visited: BTreeSet<BlockId>,
}

impl NifContext<'_> {
    /// Converts one block, or returns `None` when it is unknown or repeated.
    fn entity(&mut self, block: BlockId) -> Option<ConvertedEntity> {
        if !self.visited.insert(block) {
            return None;
        }

        if let Some(node) = self.scene.nodes.get(&block).cloned() {
            return Some(self.node(&node));
        }

        let shape = self.scene.shapes.get(&block).cloned()?;

        Some(self.shape(&shape))
    }

    /// Converts a group node and its children.
    fn node(&mut self, node: &NifNode) -> ConvertedEntity {
        let children = node
            .children
            .iter()
            .filter_map(|child| self.entity(*child))
            .collect();

        ConvertedEntity {
            name: node.name.clone(),
            transform: to_bevy_transform(node.local_transform),
            mesh: None,
            children,
        }
    }

    /// Converts a shape entity.
    fn shape(&mut self, shape: &NifShape) -> ConvertedEntity {
        let mesh = shape.mesh.and_then(|mesh| self.converted_mesh(mesh, shape));

        ConvertedEntity {
            name: shape.name.clone(),
            transform: to_bevy_transform(shape.local_transform),
            mesh,
            children: Vec::new(),
        }
    }

    /// Converts one shape's mesh and material.
    fn converted_mesh(&mut self, id: MeshId, shape: &NifShape) -> Option<ConvertedMesh> {
        let data = self.scene.meshes.get(&id)?.clone();
        let ir_material = shape
            .material
            .and_then(|material| self.scene.materials.get(&material).cloned());
        let normal_map = ir_material
            .as_ref()
            .is_some_and(|material| material.normal_texture.is_some());
        let key = MeshCacheKey {
            path: self.path.clone(),
            mesh: id,
        };
        let cached = self
            .conversion
            .mesh_handle(key, &data, normal_map, self.meshes);
        let material = match (shape.material, ir_material) {
            (Some(material_id), Some(ir)) => {
                let key = MaterialCacheKey {
                    path: self.path.clone(),
                    material: material_id,
                };

                self.conversion
                    .material_handle(key, &ir, self.source, self.images, self.materials)
            }
            _ => self.conversion.fallback_material(self.materials),
        };

        Some(ConvertedMesh {
            mesh: cached.handle,
            material,
            bounds: cached.bounds,
        })
    }
}

/// Builds one Bevy mesh from IR geometry.
pub(crate) fn build_mesh(source: &NifMesh, normal_map: bool) -> (Mesh, Aabb3d) {
    build_mesh_with_indices(source, source.indices.clone(), normal_map)
}

/// Builds a Bevy mesh with a filtered triangle list.
///
/// The vertex arrays keep their original order; only the index buffer changes.
#[must_use]
pub fn mesh_from_indices(source: &NifMesh, indices: Vec<u32>) -> Mesh {
    let (mesh, _bounds) = build_mesh_with_indices(source, indices, false);

    mesh
}

/// Builds a Bevy mesh with a filtered triangle list and hanging skirts.
///
/// Neighbouring terrain chunks do not share edge vertices, so each chunk hangs
/// a vertical skirt from its outer perimeter. The skirt hides the gap where a
/// coarser chunk meets a finer one.
#[must_use]
pub fn mesh_from_indices_with_skirts(source: &NifMesh, indices: Vec<u32>, depth: f32) -> Mesh {
    let (mut mesh, _bounds) = build_mesh_with_indices(source, indices, false);

    super::skirt::add_skirts(&mut mesh, depth);

    mesh
}

/// Builds a Bevy mesh with a filtered triangle list, a second UV set, and skirts.
///
/// Generated terrain uses the second UV channel for its block-wide landscape
/// weight map, which NIF geometry does not normally carry.
#[must_use]
pub fn mesh_from_indices_with_skirts_and_uv1(
    source: &NifMesh,
    indices: Vec<u32>,
    uv1: &[[f32; 2]],
    depth: f32,
) -> Mesh {
    let (mut mesh, _bounds) = build_mesh_with_indices(source, indices, false);

    if uv1.len() == source.positions.len() {
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, uv1.to_vec());
    }

    super::skirt::add_skirts(&mut mesh, depth);

    mesh
}

/// Builds one Bevy mesh from IR geometry and an index subset.
fn build_mesh_with_indices(
    source: &NifMesh,
    indices: Vec<u32>,
    normal_map: bool,
) -> (Mesh, Aabb3d) {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    let positions = position_attribute(source);
    let bounds = bounds_from_positions(&positions);

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    insert_normals(&mut mesh, source);
    insert_uvs(&mut mesh, source);
    insert_colors(&mut mesh, source);

    let tangents = tangent_attribute(source);
    let has_tangents = tangents.is_some();

    if let Some(tangents) = tangents {
        mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, tangents);
    }

    mesh.insert_indices(Indices::U32(indices));
    generate_tangents(&mut mesh, normal_map && !has_tangents);

    (mesh, bounds)
}

/// Converts positions and keeps the input order.
fn position_attribute(source: &NifMesh) -> Vec<[f32; 3]> {
    source
        .positions
        .iter()
        .map(|position| {
            let position = to_bevy(*position);

            [position.x, position.y, position.z]
        })
        .collect()
}

/// Inserts authored normals, or computes them from the triangles.
fn insert_normals(mesh: &mut Mesh, source: &NifMesh) {
    if source.normals.len() == source.positions.len() {
        let normals: Vec<[f32; 3]> = source
            .normals
            .iter()
            .map(|normal| {
                let normal = to_bevy(*normal);

                [normal.x, normal.y, normal.z]
            })
            .collect();

        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    } else {
        mesh.compute_normals();
    }
}

/// Inserts the first UV set when it matches the vertex count.
fn insert_uvs(mesh: &mut Mesh, source: &NifMesh) {
    if source.uvs.len() != source.positions.len() {
        return;
    }

    let uvs: Vec<[f32; 2]> = source
        .uvs
        .iter()
        .map(|uv| {
            let uv = uv2(*uv);

            [uv.x, uv.y]
        })
        .collect();

    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
}

/// Inserts vertex colours when they match the vertex count.
fn insert_colors(mesh: &mut Mesh, source: &NifMesh) {
    if source.colors.len() != source.positions.len() {
        return;
    }

    let colors: Vec<[f32; 4]> = source
        .colors
        .iter()
        .map(|color| {
            let color = color4(*color);

            [color.x, color.y, color.z, color.w]
        })
        .collect();

    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
}

/// Converts authored tangents and their handedness.
fn tangent_attribute(source: &NifMesh) -> Option<Vec<[f32; 4]>> {
    if source.tangents.len() != source.positions.len()
        || source.normals.len() != source.positions.len()
    {
        return None;
    }

    let mut tangents = Vec::with_capacity(source.tangents.len());

    for (index, authored) in source.tangents.iter().enumerate() {
        let tangent = authored.tangent.normalized();

        if tangent.length() <= f32::EPSILON {
            return None;
        }

        let normal = source.normals[index];
        let handedness = handedness(normal, *authored);
        let tangent = to_bevy(tangent);

        tangents.push([tangent.x, tangent.y, tangent.z, handedness]);
    }

    Some(tangents)
}

/// Returns the tangent handedness from the authored bitangent.
fn handedness(normal: Vector3, authored: Tangent) -> f32 {
    if normal.cross(authored.tangent).dot(authored.bitangent) < 0.0 {
        -1.0
    } else {
        1.0
    }
}

/// Generates tangents only when the material samples a normal map.
fn generate_tangents(mesh: &mut Mesh, needed: bool) {
    if !needed {
        return;
    }

    if let Err(error) = mesh.generate_tangents() {
        warn!(%error, "tangents could not be generated");
    }
}

/// Converts a NIF UV. The V direction is kept as authored.
fn uv2(value: Vector2) -> Vec2 {
    Vec2::new(value.x, value.y)
}

/// Converts an IR colour into Bevy's linear four-component form.
fn color4(value: NifColor) -> Vec4 {
    Vec4::new(value.red, value.green, value.blue, value.alpha)
}
