//! A drawable scene built from one runtime cell window.

use std::collections::{BTreeMap, HashSet};

use openfnv_assets::AssetSource;
use openfnv_core::FormId;
use openfnv_formats_dds::Dds;
use openfnv_formats_nif::{Nif, Scene};
use openfnv_models::ModelCache;
use openfnv_world::World;

use crate::{RenderMaterial, Vertex, terrain_meshes};

use super::chunk::{build_statics, default_material, terrain_texture};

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

        for handle in &cells {
            let Some(landscape) = world.landscape(*handle) else {
                continue;
            };
            let Some(grid) = world.cell(*handle).and_then(|cell| cell.grid()) else {
                continue;
            };

            for mesh in terrain_meshes(landscape, grid.x, grid.y) {
                let texture = mesh
                    .base_texture
                    .and_then(|texture| {
                        terrain_texture(world, assets, texture, &mut missing_textures)
                    })
                    .map(|dds| scene.push_texture(dds));

                if texture.is_some() {
                    scene.textured += 1;
                }

                scene.meshes.push(SceneMesh {
                    vertices: mesh.vertices,
                    indices: mesh.indices,
                    material: default_material(),
                    texture,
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
        let statics = build_statics(world, assets, &cells, &outside_cells, models);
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

    /// Appends a texture source and returns the index stored in [`SceneMesh::texture`].
    fn push_texture(&mut self, texture: Dds) -> usize {
        self.textures.push(texture);

        self.textures.len() - 1
    }
}

/// Loads one NIF scene from the mesh archive for sky and test readers.
pub(crate) fn load_scene(assets: &AssetSource, model: &str) -> Option<Scene> {
    let nif = Nif::from_shared_bytes(assets.read_model(model)?).ok()?;

    nif.build_scene().ok()
}
