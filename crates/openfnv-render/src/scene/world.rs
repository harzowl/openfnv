//! A drawable scene built from one runtime cell window.

use std::collections::{BTreeMap, HashSet};

use openfnv_assets::AssetSource;
use openfnv_core::FormId;
use openfnv_formats_dds::Dds;
use openfnv_formats_nif::{Nif, Scene};
use openfnv_models::ModelCache;
use openfnv_world::World;

use crate::terrain::TerrainMesh;
use crate::{RenderMaterial, Vertex};

use super::chunk::default_material;
use super::chunk_static::{Statics, terrain_boundary_snapshot, terrain_texture_paths};

/// One mesh ready for a host asset.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneMesh {
    /// World-space vertices.
    pub vertices: Vec<Vertex>,

    /// Triangle indices into `vertices`.
    pub indices: Vec<u32>,

    /// Material state and texture paths.
    pub material: RenderMaterial,

    /// Index into [`WorldScene::textures`], or none for an untextured mesh.
    pub texture: Option<usize>,

    /// Blended landscape layer data when this mesh is a terrain quadrant.
    pub terrain: Option<TerrainSurface>,
}

impl SceneMesh {
    /// Builds a scene mesh that carries no terrain layer data.
    #[must_use]
    pub fn without_terrain(
        vertices: Vec<Vertex>,
        indices: Vec<u32>,
        material: RenderMaterial,
        texture: Option<usize>,
    ) -> Self {
        Self {
            vertices,
            indices,
            material,
            texture,
            terrain: None,
        }
    }
}

/// One terrain quadrant's blended texture layers and per-vertex weights.
#[derive(Debug, Clone, PartialEq)]
pub struct TerrainSurface {
    /// Index into the containing scene's texture list for each palette layer.
    pub layers: Vec<Option<usize>>,

    /// Row-major per-vertex weights, one row per vertex and one column per layer.
    pub weights: Vec<f32>,
}

/// One cell window's terrain and statics, ready for a host.
#[derive(Default)]
pub struct WorldScene {
    /// Terrain meshes first, then statics.
    pub meshes: Vec<SceneMesh>,

    /// Texture sources in first-use order, indexed by [`SceneMesh::texture`].
    pub textures: Vec<Dds>,

    /// Number of leading terrain meshes.
    pub terrain: usize,

    /// Textured draws that resolved a real image.
    pub textured: usize,

    /// Models skipped because they failed to load.
    pub skipped: usize,

    /// Missing texture paths and how many draws requested them.
    pub missing_textures: BTreeMap<String, usize>,
}

impl WorldScene {
    /// Builds a cell window scene from the runtime world and game archives.
    ///
    /// Covers cells within `radius` of `cell`. Returns `None` when the cell
    /// FormID is not in the world.
    #[must_use]
    pub fn build(
        world: &World,
        cell: FormId,
        assets: &AssetSource,
        models: &ModelCache,
        radius: i32,
    ) -> Option<Self> {
        let span = tracing::trace_span!(
            "build_world_scene",
            cell = cell.raw(),
            meshes = tracing::field::Empty,
            textures = tracing::field::Empty,
            skipped = tracing::field::Empty
        );
        let _enter = span.enter();
        let cell_handle = world.cell_by_id(cell)?;
        let cells = world.cells_around(cell_handle, radius);
        let mut scene = Self::default();
        let mut missing_textures = BTreeMap::new();
        let mut terrain_textures = BTreeMap::new();

        for handle in &cells {
            let Some(cell_data) = world.cell(*handle) else {
                continue;
            };
            let Some(grid) = cell_data.grid() else {
                continue;
            };
            let Some(landscape) = world.landscape(*handle) else {
                continue;
            };
            let boundary = terrain_boundary_snapshot(world, cell_data);
            let texture_paths = terrain_texture_paths(world, landscape, &boundary);

            for mesh in TerrainMesh::for_landscape_resolved(
                landscape,
                grid.x,
                grid.y,
                &texture_paths,
                Some(&boundary),
            ) {
                let crate::terrain::TerrainMesh {
                    vertices,
                    indices,
                    layers,
                    weights,
                    ..
                } = mesh;
                let surface = TerrainSurface::from_layers(
                    &layers,
                    weights,
                    &texture_paths,
                    assets,
                    &mut missing_textures,
                    &mut terrain_textures,
                    &mut scene.textures,
                );

                if surface.layers.iter().any(Option::is_some) {
                    scene.textured += 1;
                }

                let texture = surface.layers.first().copied().flatten();
                scene.meshes.push(SceneMesh {
                    vertices,
                    indices,
                    material: default_material(),
                    texture,
                    terrain: Some(surface),
                });
                scene.terrain += 1;
            }
        }

        let mut in_cells = HashSet::new();

        for handle in &cells {
            if let Some(cell) = world.cell(*handle) {
                in_cells.extend(cell.references().iter().copied());
            }
        }

        let outside_cells: Vec<_> = world
            .references_in_window(cell_handle, radius)
            .into_iter()
            .filter(|handle| !in_cells.contains(handle))
            .collect();
        let statics = Statics::from_world(world, assets, &cells, &outside_cells, models);
        scene.textured += statics.textured;
        scene.skipped = statics.skipped;

        for (path, count) in statics.missing_textures {
            *missing_textures.entry(path).or_default() += count;
        }

        scene.missing_textures = missing_textures;

        for (path, count) in &scene.missing_textures {
            tracing::warn!(texture = path, count, "missing texture fallback");
        }

        let offset = scene.textures.len();
        let texture_count = statics.textures.len();
        scene.textures.extend(statics.textures);

        for mut mesh in statics.meshes {
            mesh.texture = mesh.texture.map(|index| offset + index);
            scene.meshes.push(mesh);
        }

        debug_assert_eq!(scene.textures.len(), offset + texture_count);
        span.record("meshes", scene.meshes.len());
        span.record("textures", scene.textures.len());
        span.record("skipped", scene.skipped);
        tracing::info!(
            cell = cell.raw(),
            meshes = scene.meshes.len(),
            skipped = scene.skipped,
            "scene ready"
        );

        Some(scene)
    }
}

/// Loads one NIF scene from the mesh archive for sky and test readers.
pub(crate) fn load_scene(assets: &AssetSource, model: &str) -> Option<Scene> {
    let nif = Nif::from_shared_bytes(assets.read_model(model)?).ok()?;

    nif.build_scene().ok()
}
