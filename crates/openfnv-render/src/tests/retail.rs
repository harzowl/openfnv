//! The first retail terrain frame.

use openfnv_data::Landscape;
use openfnv_formats_bsa::{Archive, ArchivePath};
use openfnv_formats_dds::Dds;
use openfnv_formats_esm::PluginSet;
use openfnv_loader::Loader;
use openfnv_world::World;

use crate::{
    Camera, DrawCall, Gpu, GpuMesh, GpuTexture, PipelineKey, RenderMaterial, RenderTarget, Renderer,
};

/// The Goodsprings cell FormID.
const GOODSPRINGS: u32 = 0x000d_aebb;

/// The capture width.
const WIDTH: u32 = 1280;

/// The capture height.
const HEIGHT: u32 = 720;

#[test]
fn renders_goodsprings_terrain_when_available() {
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

    render(&gpu, &world, &archives, landscape, [grid.x, grid.y]);
}

/// Opens the retail texture archives.
struct Archives {
    /// `Fallout - Textures.bsa`.
    primary: Option<Archive>,

    /// `Fallout - Textures2.bsa`.
    secondary: Option<Archive>,
}

impl Archives {
    /// Opens both texture archives when present.
    fn open(directory: &std::path::Path) -> Self {
        let open = |name: &str| Archive::open(directory.join(name)).ok();

        Self {
            primary: open("Fallout - Textures.bsa"),
            secondary: open("Fallout - Textures2.bsa"),
        }
    }

    /// Reads one texture by its record path.
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        let path = ArchivePath::texture(path).ok()?;

        self.primary
            .as_ref()
            .and_then(|archive| archive.read(&path).ok())
            .or_else(|| {
                self.secondary
                    .as_ref()
                    .and_then(|archive| archive.read(&path).ok())
            })
    }
}

/// Resolves a landscape texture through its texture set.
fn load_texture(
    gpu: &Gpu,
    world: &World,
    archives: &Archives,
    texture: openfnv_core::FormId,
) -> Option<GpuTexture> {
    let form = world.form(texture)?;
    let land = world.land_texture(form)?;
    let set_form = world.form(land.texture_set?)?;
    let set = world.texture_set(set_form)?;
    let bytes = archives.read(set.diffuse.as_deref()?)?;
    let dds = Dds::from_bytes(bytes).ok()?;

    gpu.upload_texture(&dds)
}

/// Resolves each quadrant's base texture, falling back to white.
fn resolve_textures(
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
                .and_then(|texture| load_texture(gpu, world, archives, texture));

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

/// Renders every quadrant and checks that the terrain reaches the image.
fn render(gpu: &Gpu, world: &World, archives: &Archives, landscape: &Landscape, grid: [i32; 2]) {
    let meshes = crate::terrain_meshes(landscape, grid[0], grid[1]);
    let uploaded: Vec<GpuMesh> = meshes
        .iter()
        .filter_map(|mesh| gpu.upload_terrain(mesh))
        .collect();
    let (textures, textured) = resolve_textures(gpu, world, archives, &meshes);

    assert_eq!(uploaded.len(), 4);
    assert!(textured > 0, "no quadrant texture resolved");

    let key = PipelineKey::from_render(&RenderMaterial::from_nif(
        &openfnv_formats_nif::Material::default(),
    ));
    let draws: Vec<DrawCall<'_>> = uploaded
        .iter()
        .zip(&textures)
        .map(|(mesh, texture)| DrawCall { mesh, texture, key })
        .collect();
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
    let lit = pixels
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|pixel| pixel[0] > 8 || pixel[1] > 8 || pixel[2] > 8)
        .count();
    let coverage = lit as f32 / (WIDTH * HEIGHT) as f32;

    assert!(coverage > 0.1, "terrain covers {coverage} of the frame");
    write_ppm(&pixels);
}

/// Returns a one-pixel white DDS payload.
fn white_dds() -> openfnv_formats_dds::Dds {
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

    openfnv_formats_dds::Dds::from_bytes(bytes).expect("dds")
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

    let path = std::path::PathBuf::from(directory).join("goodsprings-terrain.ppm");
    std::fs::write(path, ppm).expect("write capture");
}
