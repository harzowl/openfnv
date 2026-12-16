//! A drawable scene built from one runtime cell.

use std::collections::{BTreeMap, HashMap, HashSet};

use openfnv_assets::AssetSource;
use openfnv_core::{FormId, TransformMatrix};
use openfnv_data::RecordKind;
use openfnv_formats_dds::Dds;
use openfnv_formats_nif::{Material, Nif, Scene};
use openfnv_world::{ReferenceHandle, World};

use crate::{
    RenderMaterial, Vertex, multiply, place_scene_with_transform, placement_transform,
    reference_transform, terrain_meshes,
};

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

/// Parsed NIF scenes kept across cell rebuilds.
#[derive(Default)]
pub struct SceneCache {
    /// Model path to parsed scene.
    scenes: HashMap<String, Option<Scene>>,
}

impl SceneCache {
    /// Parses a model once and reuses it.
    fn scene(&mut self, assets: &AssetSource, model: &str) -> Option<&Scene> {
        self.scenes
            .entry(model.to_string())
            .or_insert_with(|| load_scene(assets, model))
            .as_ref()
    }
}

/// One cell's terrain and statics, ready for a host.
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
    /// Builds a cell scene from the runtime world and the game archives.
    ///
    /// Covers cells within `radius` of `cell`. Returns `None` when the cell
    /// FormID is not in the world.
    #[must_use]
    pub fn build(
        world: &World,
        cell: FormId,
        assets: &AssetSource,
        scenes: &mut SceneCache,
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
        let statics = build_statics(world, assets, &cells, &outside_cells, scenes);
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

/// The default pipeline state for terrain and untextured meshes.
fn default_material() -> RenderMaterial {
    RenderMaterial::from_nif(&Material::default())
}

/// Resolves a landscape texture through its texture set.
fn terrain_texture(
    world: &World,
    assets: &AssetSource,
    texture: FormId,
    missing: &mut BTreeMap<String, usize>,
) -> Option<Dds> {
    let form = world.form(texture)?;
    let land = world.land_texture(form)?;
    let set_form = world.form(land.texture_set?)?;
    let set = world.texture_set(set_form)?;
    let path = set.diffuse.as_deref()?;
    let bytes = assets.read_texture(path);
    let dds = bytes.and_then(|bytes| Dds::from_bytes(bytes).ok());

    if dds.is_none() {
        *missing.entry(path.to_string()).or_default() += 1;
    }

    dds
}

/// Statics collected before their textures are merged into the scene.
#[derive(Default)]
struct Statics {
    /// Scene meshes in terrain-first order; see `SceneMesh`.
    meshes: Vec<SceneMesh>,

    /// Texture sources, in first-use order.
    textures: Vec<Dds>,

    /// Texture path to loaded index, including cached misses.
    texture_indices: HashMap<String, Option<usize>>,

    /// Number of scene meshes that resolved a real texture.
    textured: usize,

    /// Models skipped because they failed to load.
    skipped: usize,

    /// Missing texture paths and how many draws requested them.
    missing_textures: BTreeMap<String, usize>,
}

impl Statics {
    /// Returns the texture index for a NIF path, adding it the first time.
    fn texture(&mut self, assets: &AssetSource, path: Option<&str>) -> Option<usize> {
        let path = path?;

        if path.is_empty() {
            return None;
        }

        if let Some(index) = self.texture_indices.get(path) {
            if index.is_none() {
                *self.missing_textures.entry(path.to_string()).or_default() += 1;
            }

            return *index;
        }

        let index = assets
            .read_archive_path(path)
            .and_then(|bytes| Dds::from_bytes(bytes).ok())
            .map(|dds| {
                self.textures.push(dds);

                self.textures.len() - 1
            });

        if index.is_none() {
            *self.missing_textures.entry(path.to_string()).or_default() += 1;
        }

        self.texture_indices.insert(path.to_string(), index);

        index
    }
}

/// Builds the enabled placed static references of one cell window.
fn build_statics(
    world: &World,
    assets: &AssetSource,
    cells: &[openfnv_world::CellHandle],
    outside_cells: &[ReferenceHandle],
    scenes: &mut SceneCache,
) -> Statics {
    let mut result = Statics::default();
    let context = StaticContext { world, assets };

    for handle in cells {
        let Some(cell) = world.cell(*handle) else {
            continue;
        };

        for handle in cell.references() {
            if !world.reference_enabled(*handle) {
                continue;
            }

            let Some(reference) = world.reference(*handle) else {
                continue;
            };

            add_reference(&context, reference, scenes, &mut result);
        }
    }

    for handle in outside_cells {
        let Some(reference) = world.reference(*handle) else {
            continue;
        };

        add_reference(&context, reference, scenes, &mut result);
    }

    result
}

/// Shared inputs for static placement and extraction.
struct StaticContext<'a> {
    /// World snapshot read during scene extraction.
    world: &'a World,

    /// Game archives.
    assets: &'a AssetSource,
}

/// Places one reference's models into the static list.
fn add_reference(
    context: &StaticContext<'_>,
    reference: &openfnv_world::Reference,
    scenes: &mut SceneCache,
    result: &mut Statics,
) {
    let Some(base) = context.world.form_data(reference.base()) else {
        return;
    };

    match base.kind() {
        RecordKind::Static | RecordKind::Door => {
            let Some(model) = context
                .world
                .static_data(reference.base())
                .and_then(|stat| stat.model.as_deref())
            else {
                return;
            };

            add_model(
                context,
                model,
                &reference_transform(reference.data()),
                scenes,
                result,
            );
        }
        RecordKind::StaticCollection => {
            add_collection(context, reference, result, scenes);
        }
        _ => {}
    }
}

/// Adds every part placement of a static collection.
fn add_collection(
    context: &StaticContext<'_>,
    reference: &openfnv_world::Reference,
    result: &mut Statics,
    scenes: &mut SceneCache,
) {
    let Some(collection) = context.world.static_collection_data(reference.base()) else {
        return;
    };
    let base = reference_transform(reference.data());

    for part in &collection.parts {
        let Some(form) = context.world.form(part.base) else {
            continue;
        };
        let Some(model) = context
            .world
            .static_data(form)
            .and_then(|stat| stat.model.as_deref())
        else {
            continue;
        };

        for placement in &part.placements {
            let transform = multiply(&base, &placement_transform(placement));

            add_model(context, model, &transform, scenes, result);
        }
    }
}

/// Adds each mesh of one model and counts the model when it fails to load.
fn add_model(
    context: &StaticContext<'_>,
    model: &str,
    transform: &TransformMatrix,
    scenes: &mut SceneCache,
    result: &mut Statics,
) {
    let Some(scene) = scenes.scene(context.assets, model) else {
        result.skipped += 1;

        return;
    };

    for placed in place_scene_with_transform(scene, transform) {
        let material = RenderMaterial::from_nif(&placed.material);
        let path = placed
            .material
            .textures
            .as_ref()
            .and_then(|set| set.paths.iter().find(|path| !path.is_empty()))
            .map(String::as_str);
        let texture = result.texture(context.assets, path);

        if texture.is_some() {
            result.textured += 1;
        }

        result.meshes.push(SceneMesh {
            vertices: Vertex::from_mesh(&placed),
            indices: placed.geometry.indices,
            material,
            texture,
        });
    }
}

/// Loads one NIF scene from the mesh archive.
pub(crate) fn load_scene(assets: &AssetSource, model: &str) -> Option<Scene> {
    let nif = Nif::from_bytes(assets.read_model(model)?).ok()?;

    nif.build_scene().ok()
}
