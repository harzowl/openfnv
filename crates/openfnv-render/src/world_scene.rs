//! A drawable scene built from one runtime cell.

use std::collections::{HashMap, HashSet};

use openfnv_assets::AssetSource;
use openfnv_core::FormId;
use openfnv_data::RecordKind;
use openfnv_formats_dds::Dds;
use openfnv_formats_nif::{Material, Nif, Scene};
use openfnv_world::{DEFAULT_CELL_RADIUS, World};

use crate::{
    DrawCall, GpuMesh, GpuTexture, PipelineKey, RenderMaterial, Vertex, multiply,
    place_scene_with_transform, placement_transform, reference_transform, terrain_meshes,
};

/// One cell's uploaded terrain and statics.
pub struct WorldScene {
    /// Terrain meshes first, then statics.
    pub meshes: Vec<GpuMesh>,

    /// Pipeline key per mesh.
    pub keys: Vec<PipelineKey>,

    /// Uploaded textures, with white at index zero.
    pub textures: Vec<GpuTexture>,

    /// Texture index per mesh.
    pub texture_for: Vec<usize>,

    /// Number of leading terrain meshes.
    pub terrain: usize,

    /// Textured draws that resolved a real image.
    pub textured: usize,

    /// Models skipped because they failed to load.
    pub skipped: usize,
}

impl WorldScene {
    /// Builds a cell scene from the runtime world and the game archives.
    pub fn build(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        world: &World,
        cell: FormId,
        assets: &AssetSource,
    ) -> Option<Self> {
        let cell_handle = world.cell_by_id(cell)?;
        let cells = world.cells_around(cell_handle, DEFAULT_CELL_RADIUS);
        let mut scene = Self::new(device, queue);

        for handle in &cells {
            let Some(landscape) = world.landscape(*handle) else {
                continue;
            };
            let Some(grid) = world.cell(*handle).and_then(|cell| cell.grid()) else {
                continue;
            };

            for mesh in &terrain_meshes(landscape, grid.x, grid.y) {
                let Some(uploaded) = GpuMesh::from_parts(device, &mesh.vertices, &mesh.indices)
                else {
                    continue;
                };
                let texture = mesh
                    .base_texture
                    .and_then(|texture| terrain_texture(device, queue, world, assets, texture));
                let index = match texture {
                    Some(texture) => {
                        scene.textured += 1;
                        scene.push_texture(texture)
                    }
                    None => 0,
                };

                scene.meshes.push(uploaded);
                scene.keys.push(default_key());
                scene.texture_for.push(index);
                scene.terrain += 1;
            }
        }

        let mut in_cells = HashSet::new();

        for handle in &cells {
            if let Some(cell) = world.cell(*handle) {
                in_cells.extend(cell.references().iter().copied());
            }
        }

        let doors: Vec<_> = world
            .references_in_window(cell_handle, DEFAULT_CELL_RADIUS)
            .into_iter()
            .filter(|handle| !in_cells.contains(handle))
            .filter(|handle| {
                world
                    .reference(*handle)
                    .is_some_and(|reference| reference.data().teleport.is_some())
            })
            .collect();
        let statics = build_statics(device, queue, world, assets, &cells, &doors);
        let Statics {
            meshes,
            texture_for,
            keys,
            textures,
            textured,
            skipped,
            ..
        } = statics;
        scene.textured += textured;
        scene.skipped = skipped;

        let mut remap = vec![0usize; textures.len()];

        for (old, texture) in textures.into_iter().enumerate().skip(1) {
            scene.textures.push(texture);
            remap[old] = scene.textures.len() - 1;
        }

        for ((mesh, texture), key) in meshes.into_iter().zip(texture_for).zip(keys) {
            scene.meshes.push(mesh);
            scene.keys.push(key);
            scene.texture_for.push(remap[texture]);
        }

        Some(scene)
    }

    /// Returns one draw per mesh in scene order.
    #[must_use]
    pub fn draws(&self) -> Vec<DrawCall<'_>> {
        self.meshes
            .iter()
            .zip(&self.texture_for)
            .zip(&self.keys)
            .map(|((mesh, texture), key)| DrawCall {
                mesh,
                texture: &self.textures[*texture],
                key: *key,
            })
            .collect()
    }

    /// Creates a scene with the white fallback texture.
    fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        Self {
            meshes: Vec::new(),
            keys: Vec::new(),
            textures: vec![white_texture(device, queue)],
            texture_for: Vec::new(),
            terrain: 0,
            textured: 0,
            skipped: 0,
        }
    }

    /// Appends an uploaded texture and returns its index.
    fn push_texture(&mut self, texture: GpuTexture) -> usize {
        self.textures.push(texture);

        self.textures.len() - 1
    }
}

/// The default pipeline key for terrain and untextured meshes.
fn default_key() -> PipelineKey {
    PipelineKey::from_render(&RenderMaterial::from_nif(&Material::default()))
}

/// Resolves a landscape texture through its texture set.
fn terrain_texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    world: &World,
    assets: &AssetSource,
    texture: FormId,
) -> Option<GpuTexture> {
    let form = world.form(texture)?;
    let land = world.land_texture(form)?;
    let set_form = world.form(land.texture_set?)?;
    let set = world.texture_set(set_form)?;
    let bytes = assets.read_texture(set.diffuse.as_deref()?)?;
    let dds = Dds::from_bytes(bytes).ok()?;

    GpuTexture::upload(device, queue, &dds)
}

/// Statics uploaded before their textures are merged into the scene.
struct Statics {
    /// Uploaded meshes.
    meshes: Vec<GpuMesh>,

    /// Texture index per mesh.
    texture_for: Vec<usize>,

    /// Pipeline key per mesh.
    keys: Vec<PipelineKey>,

    /// Uploaded textures, with white at index zero.
    textures: Vec<GpuTexture>,

    /// Texture path to index.
    texture_indices: HashMap<String, usize>,

    /// Textured draws.
    textured: usize,

    /// Models skipped because they failed to load.
    skipped: usize,
}

impl Statics {
    /// Creates the static list with a white fallback.
    fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        Self {
            meshes: Vec::new(),
            texture_for: Vec::new(),
            keys: Vec::new(),
            textures: vec![white_texture(device, queue)],
            texture_indices: HashMap::new(),
            textured: 0,
            skipped: 0,
        }
    }

    /// Returns the texture index for a NIF path, uploading the first time.
    fn texture(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        assets: &AssetSource,
        path: Option<&str>,
    ) -> usize {
        let Some(path) = path else {
            return 0;
        };

        if let Some(index) = self.texture_indices.get(path) {
            return *index;
        }

        let index = assets
            .read_archive_path(path)
            .and_then(|bytes| Dds::from_bytes(bytes).ok())
            .and_then(|dds| GpuTexture::upload(device, queue, &dds))
            .map(|texture| {
                self.textures.push(texture);

                self.textures.len() - 1
            })
            .unwrap_or(0);

        self.texture_indices.insert(path.to_string(), index);
        index
    }
}

/// Builds the placed static references of one cell.
fn build_statics(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    world: &World,
    assets: &AssetSource,
    cells: &[openfnv_world::CellHandle],
    doors: &[openfnv_world::ReferenceHandle],
) -> Statics {
    let mut result = Statics::new(device, queue);
    let mut scenes: HashMap<String, Option<Scene>> = HashMap::new();
    let context = StaticContext {
        device,
        queue,
        world,
        assets,
    };

    for handle in cells {
        let Some(cell) = world.cell(*handle) else {
            continue;
        };

        for reference in cell.references() {
            let Some(reference) = world.reference(*reference) else {
                continue;
            };

            add_reference(&context, reference, &mut scenes, &mut result);
        }
    }

    for handle in doors {
        let Some(reference) = world.reference(*handle) else {
            continue;
        };

        add_reference(&context, reference, &mut scenes, &mut result);
    }

    result
}

/// Shared inputs for static placement and upload.
struct StaticContext<'a> {
    /// GPU device.
    device: &'a wgpu::Device,

    /// GPU queue.
    queue: &'a wgpu::Queue,

    /// Runtime world.
    world: &'a World,

    /// Game archives.
    assets: &'a AssetSource,
}

/// Places one reference's models into the static list.
fn add_reference(
    context: &StaticContext<'_>,
    reference: &openfnv_world::Reference,
    scenes: &mut HashMap<String, Option<Scene>>,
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

/// Uploads every part placement of a static collection.
fn add_collection(
    context: &StaticContext<'_>,
    reference: &openfnv_world::Reference,
    result: &mut Statics,
    scenes: &mut HashMap<String, Option<Scene>>,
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

/// Uploads one model with a world transform.
fn add_model(
    context: &StaticContext<'_>,
    model: &str,
    transform: &[[f32; 4]; 4],
    scenes: &mut HashMap<String, Option<Scene>>,
    result: &mut Statics,
) {
    let scene = scenes
        .entry(model.to_string())
        .or_insert_with(|| load_scene(context.assets, model));
    let Some(scene) = scene.as_ref() else {
        result.skipped += 1;

        return;
    };

    for placed in place_scene_with_transform(scene, transform) {
        let key = PipelineKey::from_material(&placed.material);
        let path = placed
            .material
            .textures
            .as_ref()
            .and_then(|set| set.paths.iter().find(|path| !path.is_empty()))
            .map(String::as_str);
        let texture = result.texture(context.device, context.queue, context.assets, path);

        if texture != 0 {
            result.textured += 1;
        }

        let vertices = Vertex::from_mesh(&placed);

        if let Some(mesh) = GpuMesh::from_parts(context.device, &vertices, &placed.geometry.indices)
        {
            result.meshes.push(mesh);
            result.texture_for.push(texture);
            result.keys.push(key);
        }
    }
}

/// Loads one NIF scene from the mesh archive.
fn load_scene(assets: &AssetSource, model: &str) -> Option<Scene> {
    let nif = Nif::from_bytes(assets.read_model(model)?).ok()?;

    nif.build_scene().ok()
}

/// Uploads the one-pixel white fallback texture.
// TODO(#134): replace with the missing-texture diagnostic.
fn white_texture(device: &wgpu::Device, queue: &wgpu::Queue) -> GpuTexture {
    GpuTexture::upload(device, queue, &white_dds()).expect("white fallback texture")
}

/// Returns a one-pixel white DDS payload.
fn white_dds() -> Dds {
    let mut bytes = vec![0u8; 132];

    bytes[..4].copy_from_slice(b"DDS ");
    bytes[4..8].copy_from_slice(&124u32.to_le_bytes());
    bytes[12..16].copy_from_slice(&1u32.to_le_bytes());
    bytes[16..20].copy_from_slice(&1u32.to_le_bytes());
    bytes[24..28].copy_from_slice(&1u32.to_le_bytes());
    bytes[28..32].copy_from_slice(&1u32.to_le_bytes());
    bytes[76..80].copy_from_slice(&32u32.to_le_bytes());
    bytes[88..92].copy_from_slice(&32u32.to_le_bytes());
    bytes[128..].fill(0xff);

    Dds::from_bytes(bytes).expect("dds")
}
