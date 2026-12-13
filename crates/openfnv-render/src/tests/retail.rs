//! The first retail frame.

use std::collections::HashMap;
use std::path::Path;

use openfnv_data::{Landscape, RecordKind};
use openfnv_formats_bsa::{Archive, ArchivePath};
use openfnv_formats_dds::Dds;
use openfnv_formats_esm::PluginSet;
use openfnv_formats_nif::{Nif, Scene};
use openfnv_loader::Loader;
use openfnv_world::{CellHandle, World};

use crate::{
    Camera, DrawCall, Gpu, GpuMesh, GpuTexture, PipelineKey, RenderMaterial, RenderTarget,
    Renderer, Vertex, place_scene,
};

/// The Goodsprings cell FormID.
const GOODSPRINGS: u32 = 0x000d_aebb;

/// The capture width.
const WIDTH: u32 = 1280;

/// The capture height.
const HEIGHT: u32 = 720;

#[test]
fn renders_goodsprings_frame_when_available() {
    let Some(path) = openfnv_test_support::game_data_file("FalloutNV.esm") else {
        return;
    };
    let Some(gpu) = Gpu::headless() else {
        return;
    };
    let data_dir = path.parent().expect("data directory").to_path_buf();
    let set = PluginSet::open([path]).expect("open FalloutNV.esm");
    let mut world = World::new();

    Loader::load_set(&set, &mut world).expect("load plugin set");

    let cell = world
        .cell_by_id(openfnv_core::FormId::from_raw(GOODSPRINGS))
        .expect("Goodsprings cell");
    let landscape = world.landscape(cell).expect("Goodsprings landscape");
    let grid = world.cell(cell).and_then(|cell| cell.grid()).expect("grid");
    let archives = Archives::open(&data_dir);

    render(&gpu, &world, &archives, cell, landscape, [grid.x, grid.y]);
}

/// Opens the retail mesh and texture archives.
struct Archives {
    /// `Fallout - Textures.bsa`.
    primary: Option<Archive>,

    /// `Fallout - Textures2.bsa`.
    secondary: Option<Archive>,

    /// `Fallout - Meshes.bsa`.
    meshes: Option<Archive>,
}

impl Archives {
    /// Opens the archives when present.
    fn open(directory: &Path) -> Self {
        let open = |name: &str| Archive::open(directory.join(name)).ok();

        Self {
            primary: open("Fallout - Textures.bsa"),
            secondary: open("Fallout - Textures2.bsa"),
            meshes: open("Fallout - Meshes.bsa"),
        }
    }

    /// Reads a texture path that is relative to `Data\Textures`.
    fn read_texture(&self, path: &str) -> Option<Vec<u8>> {
        let path = ArchivePath::texture(path).ok()?;

        self.read_path(&path)
    }

    /// Reads a path that already includes its archive folder.
    fn read_path(&self, path: &ArchivePath) -> Option<Vec<u8>> {
        self.primary
            .as_ref()
            .and_then(|archive| archive.read(path).ok())
            .or_else(|| {
                self.secondary
                    .as_ref()
                    .and_then(|archive| archive.read(path).ok())
            })
    }

    /// Reads a model path that is relative to `Data\Meshes`.
    fn read_model(&self, model: &str) -> Option<Vec<u8>> {
        let path = ArchivePath::model(model).ok()?;

        self.meshes
            .as_ref()
            .and_then(|archive| archive.read(&path).ok())
    }
}

/// Resolves a landscape texture through its texture set.
fn terrain_texture(
    gpu: &Gpu,
    world: &World,
    archives: &Archives,
    texture: openfnv_core::FormId,
) -> Option<GpuTexture> {
    let form = world.form(texture)?;
    let land = world.land_texture(form)?;
    let set_form = world.form(land.texture_set?)?;
    let set = world.texture_set(set_form)?;
    let bytes = archives.read_texture(set.diffuse.as_deref()?)?;
    let dds = Dds::from_bytes(bytes).ok()?;

    gpu.upload_texture(&dds)
}

/// Resolves each quadrant's base texture, falling back to white.
fn terrain_textures(
    gpu: &Gpu,
    world: &World,
    archives: &Archives,
    meshes: &[crate::TerrainMesh],
) -> (Vec<GpuTexture>, usize) {
    let mut textured = 0;
    let textures = meshes
        .iter()
        .map(|mesh| {
            let loaded = mesh
                .base_texture
                .and_then(|texture| terrain_texture(gpu, world, archives, texture));

            if loaded.is_some() {
                textured += 1;
            }

            loaded.unwrap_or_else(|| {
                gpu.upload_texture(&white_dds())
                    .expect("white fallback texture")
            })
        })
        .collect();

    (textures, textured)
}

/// Uploaded static references and their textures.
struct StaticScene {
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

    /// References skipped because their model failed.
    skipped: usize,
}

impl StaticScene {
    /// Creates a scene with the white fallback texture.
    fn new(gpu: &Gpu) -> Self {
        let white = gpu
            .upload_texture(&white_dds())
            .expect("white fallback texture");

        Self {
            meshes: Vec::new(),
            texture_for: Vec::new(),
            keys: Vec::new(),
            textures: vec![white],
            texture_indices: HashMap::new(),
            skipped: 0,
        }
    }

    /// Returns the texture index for a NIF path, uploading the first time.
    fn texture(&mut self, gpu: &Gpu, archives: &Archives, path: Option<&str>) -> usize {
        let Some(path) = path else {
            return 0;
        };

        if let Some(index) = self.texture_indices.get(path) {
            return *index;
        }

        let Ok(archive_path) = ArchivePath::parse(path) else {
            self.texture_indices.insert(path.to_string(), 0);

            return 0;
        };
        let index = archives
            .read_path(&archive_path)
            .and_then(|bytes| Dds::from_bytes(bytes).ok())
            .and_then(|dds| gpu.upload_texture(&dds))
            .map(|texture| {
                self.textures.push(texture);

                self.textures.len() - 1
            })
            .unwrap_or(0);

        self.texture_indices.insert(path.to_string(), index);
        index
    }
}

/// Loads one NIF scene from the mesh archive.
fn load_scene(archives: &Archives, model: &str) -> Option<Scene> {
    let nif = Nif::from_bytes(archives.read_model(model)?).ok()?;

    nif.build_scene().ok()
}

/// Builds the placed static references of one cell.
fn build_statics(gpu: &Gpu, world: &World, archives: &Archives, cell: CellHandle) -> StaticScene {
    let mut result = StaticScene::new(gpu);
    let mut scenes: HashMap<String, Option<Scene>> = HashMap::new();
    let Some(cell) = world.cell(cell) else {
        return result;
    };

    for handle in cell.references() {
        let Some(reference) = world.reference(*handle) else {
            continue;
        };
        let Some(base) = world.form_data(reference.base()) else {
            continue;
        };

        if base.kind() != RecordKind::Static {
            continue;
        }

        let Some(model) = world
            .static_data(reference.base())
            .and_then(|stat| stat.model.as_deref())
        else {
            continue;
        };
        let scene = scenes
            .entry(model.to_string())
            .or_insert_with(|| load_scene(archives, model));
        let Some(scene) = scene.as_ref() else {
            result.skipped += 1;

            continue;
        };

        for placed in place_scene(scene, reference.data()) {
            let key = PipelineKey::from_material(&placed.material);
            let path = placed
                .material
                .textures
                .as_ref()
                .and_then(|set| set.paths.iter().find(|path| !path.is_empty()))
                .map(String::as_str);
            let texture = result.texture(gpu, archives, path);
            let vertices = Vertex::from_mesh(&placed);

            if let Some(mesh) =
                GpuMesh::from_parts(gpu.device(), &vertices, &placed.geometry.indices)
            {
                result.meshes.push(mesh);
                result.texture_for.push(texture);
                result.keys.push(key);
            }
        }
    }

    result
}

/// Renders the terrain and static references, then checks the image.
fn render(
    gpu: &Gpu,
    world: &World,
    archives: &Archives,
    cell: CellHandle,
    landscape: &Landscape,
    grid: [i32; 2],
) {
    let meshes = crate::terrain_meshes(landscape, grid[0], grid[1]);
    let uploaded: Vec<GpuMesh> = meshes
        .iter()
        .filter_map(|mesh| gpu.upload_terrain(mesh))
        .collect();
    let (textures, textured) = terrain_textures(gpu, world, archives, &meshes);
    let statics = build_statics(gpu, world, archives, cell);

    assert_eq!(uploaded.len(), 4);
    assert!(textured > 0, "no quadrant texture resolved");
    assert!(statics.meshes.len() > 10, "too few static meshes");
    assert!(statics.textures.len() > 1, "no static texture resolved");
    assert!(statics.skipped < 20, "{} models failed", statics.skipped);

    let key = PipelineKey::from_render(&RenderMaterial::from_nif(
        &openfnv_formats_nif::Material::default(),
    ));
    let mut draws: Vec<DrawCall<'_>> = uploaded
        .iter()
        .zip(&textures)
        .map(|(mesh, texture)| DrawCall { mesh, texture, key })
        .collect();

    append_static_draws(&mut draws, &statics);

    let camera = Camera::new(
        [-70_500.0, 500.0, 9_400.0],
        [-73_000.0, 1_900.0, 8_600.0],
        WIDTH as f32 / HEIGHT as f32,
    );
    let target = RenderTarget::new(gpu.device(), WIDTH, HEIGHT);
    let mut renderer = Renderer::new(gpu.device());

    renderer.render(
        gpu.device(),
        gpu.queue(),
        &target,
        &camera,
        [0.2, 0.2, -1.0],
        &draws,
    );

    let pixels = target.read(gpu.device(), gpu.queue());

    assert_coverage(&pixels);
    write_ppm(&pixels);
}

/// Appends one draw per static mesh.
fn append_static_draws<'a>(draws: &mut Vec<DrawCall<'a>>, statics: &'a StaticScene) {
    for ((mesh, texture), key) in statics
        .meshes
        .iter()
        .zip(&statics.texture_for)
        .zip(&statics.keys)
    {
        draws.push(DrawCall {
            mesh,
            texture: &statics.textures[*texture],
            key: *key,
        });
    }
}

/// Checks that lit pixels cover a meaningful part of the frame.
fn assert_coverage(pixels: &[u8]) {
    let lit = pixels
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|pixel| pixel[0] > 8 || pixel[1] > 8 || pixel[2] > 8)
        .count();
    let coverage = lit as f32 / (WIDTH * HEIGHT) as f32;

    assert!(coverage > 0.1, "frame covers {coverage}");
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

/// Writes a PPM when a capture directory is configured.
fn write_ppm(pixels: &[u8]) {
    let Some(directory) = std::env::var_os("OPENFNV_CAPTURE_DIR") else {
        return;
    };
    let mut ppm = format!("P6\n{WIDTH} {HEIGHT}\n255\n").into_bytes();

    for pixel in pixels.as_chunks::<4>().0 {
        ppm.extend_from_slice(&pixel[..3]);
    }

    let path = Path::new(&directory).join("goodsprings-frame.ppm");
    std::fs::write(path, ppm).expect("write capture");
}
