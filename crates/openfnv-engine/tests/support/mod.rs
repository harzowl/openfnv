//! Shared synthetic assets for the engine integration tests.

use std::fs;
use std::path::PathBuf;
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

use openfnv_formats::FormId;
use openfnv_formats::asset::{AssetPath, AssetSource};
use openfnv_formats::esm::{Landscape, LandscapeData, LandscapeLayer, RecordFlags};
use openfnv_formats::nif::{
    Aabb, BlockId, MaterialId, MeshId, NifMaterial, NifMesh, NifScene, NifShape,
    Transform as NifTransform, Vector2, Vector3,
};
use openfnv_formats::terrain::{Quadrant, Terrain};

/// Bytes in a DDS magic plus fixed header.
pub const DDS_HEADER_BYTES: usize = 128;

/// Bytes in one RGBA8 pixel.
pub const RGBA_BYTES: usize = 4;

const DDS_MAGIC: &[u8; 4] = b"DDS ";
const DDS_HEADER_SIZE: u32 = 124;
const DDS_PIXEL_FORMAT_SIZE: u32 = 32;
const DDS_REQUIRED_FLAGS: u32 = 0x1007;
const DDS_PIXEL_RGB: u32 = 0x40;
const DDS_PIXEL_ALPHA: u32 = 0x1;
const DDS_CAPS_TEXTURE: u32 = 0x1000;
const DDS_CAPS_COMPLEX: u32 = 0x8;
const DDS_RGBA_MASK_RED: u32 = 0x0000_00FF;
const DDS_RGBA_MASK_GREEN: u32 = 0x0000_FF00;
const DDS_RGBA_MASK_BLUE: u32 = 0x00FF_0000;
const DDS_RGBA_MASK_ALPHA: u32 = 0xFF00_0000;
const DDS_BITS_PER_PIXEL: u32 = 32;
const DDS_RESERVED_WORDS: usize = 11;

/// The checker cell size used by the fixture texture.
const CHECKER_CELL: u32 = 8;

/// The bright checker value.
const CHECKER_LIGHT: u8 = 220;

/// The dark checker value.
const CHECKER_DARK: u8 = 40;

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

/// A temporary data directory that removes itself when dropped.
pub struct TempData {
    root: PathBuf,
}

impl TempData {
    /// Creates a unique temporary data directory.
    pub fn new() -> Self {
        let unique = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let root =
            std::env::temp_dir().join(format!("openfnv-engine-test-{}-{unique}", process::id()));
        fs::create_dir_all(&root).expect("temporary data directory");

        Self { root }
    }

    /// Builds an asset source over the temporary directory.
    pub fn source(&self) -> AssetSource {
        AssetSource::new(self.root.clone(), Vec::new(), true)
    }

    /// Writes one archive-relative asset path.
    pub fn write(&self, canonical: &str, bytes: &[u8]) {
        let path = self.root.join(canonical.replace('\\', "/"));

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("temporary asset directory");
        }

        fs::write(path, bytes).expect("temporary asset file");
    }
}

impl Drop for TempData {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Parses a canonical test path.
pub fn asset_path(path: &str) -> AssetPath {
    AssetPath::parse(path).expect("test path is canonical")
}

/// Builds a checker RGBA DDS with one mip level.
pub fn checker_dds(side: u32) -> Vec<u8> {
    let mut pixels = vec![0u8; (side * side) as usize * RGBA_BYTES];

    for y in 0..side {
        for x in 0..side {
            let light = (x / CHECKER_CELL + y / CHECKER_CELL).is_multiple_of(2);
            let value = if light { CHECKER_LIGHT } else { CHECKER_DARK };
            let index = ((y * side + x) as usize) * RGBA_BYTES;
            pixels[index] = value;
            pixels[index + 1] = value;
            pixels[index + 2] = value;
            pixels[index + 3] = 255;
        }
    }

    dds_rgba(side, &pixels)
}

/// Wraps RGBA8 pixels in a minimal uncompressed DDS.
fn dds_rgba(side: u32, pixels: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(DDS_HEADER_BYTES + pixels.len());
    bytes.extend_from_slice(DDS_MAGIC);
    push_u32(&mut bytes, DDS_HEADER_SIZE);
    push_u32(&mut bytes, DDS_REQUIRED_FLAGS);
    push_u32(&mut bytes, side);
    push_u32(&mut bytes, side);
    push_u32(&mut bytes, side * RGBA_BYTES as u32);
    push_u32(&mut bytes, 0);
    push_u32(&mut bytes, 1);

    for _ in 0..DDS_RESERVED_WORDS {
        push_u32(&mut bytes, 0);
    }

    push_u32(&mut bytes, DDS_PIXEL_FORMAT_SIZE);
    push_u32(&mut bytes, DDS_PIXEL_RGB | DDS_PIXEL_ALPHA);
    push_u32(&mut bytes, 0);
    push_u32(&mut bytes, DDS_BITS_PER_PIXEL);
    push_u32(&mut bytes, DDS_RGBA_MASK_RED);
    push_u32(&mut bytes, DDS_RGBA_MASK_GREEN);
    push_u32(&mut bytes, DDS_RGBA_MASK_BLUE);
    push_u32(&mut bytes, DDS_RGBA_MASK_ALPHA);
    push_u32(&mut bytes, DDS_CAPS_TEXTURE | DDS_CAPS_COMPLEX);

    for _ in 0..4 {
        push_u32(&mut bytes, 0);
    }

    bytes.extend_from_slice(pixels);

    bytes
}

/// Appends a little-endian 32-bit field.
fn push_u32(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

/// The height base used by the flat terrain fixture.
const TERRAIN_VHGT_BASE: f32 = 0.0;

/// The number of samples in the 33x33 height grid.
const TERRAIN_GRID_SAMPLES: usize = 33 * 33;

/// The unused trailing bytes in `VHGT`.
const TERRAIN_PADDING_BYTES: usize = 3;

/// `DATA` flags for heights plus texture layers.
const TERRAIN_DATA_FLAGS: u32 = 0x1 | 0x4;

/// Half the width of the synthetic NIF quad.
const NIF_HALF_SIZE: f32 = 2.0;

/// Builds a flat synthetic cell with one base texture in every quadrant.
pub fn flat_terrain(texture: FormId) -> Terrain {
    let mut heights = Vec::with_capacity(4 + TERRAIN_GRID_SAMPLES + TERRAIN_PADDING_BYTES);
    heights.extend_from_slice(&TERRAIN_VHGT_BASE.to_le_bytes());
    heights.extend(std::iter::repeat_n(0u8, TERRAIN_GRID_SAMPLES));
    heights.extend(std::iter::repeat_n(0u8, TERRAIN_PADDING_BYTES));

    let base_textures = Quadrant::ALL
        .iter()
        .map(|quadrant| LandscapeLayer {
            texture,
            quadrant: quadrant.index() as u8,
            layer: 0,
        })
        .collect();
    let landscape = Landscape {
        form_id: FormId::from_raw(0x0012_0000),
        flags: RecordFlags::from_raw(0),
        data: LandscapeData::from_raw(TERRAIN_DATA_FLAGS),
        vertex_heights: Some(heights),
        vertex_normals: None,
        vertex_colors: None,
        base_textures,
        alpha_layers: Vec::new(),
    };

    Terrain::from_landscape(&landscape).expect("synthetic terrain decodes")
}

/// Builds one textured vertical quad as a NIF scene.
pub fn quad_scene(material: NifMaterial, lift: f32) -> NifScene {
    let mesh_id = MeshId::new(BlockId::from_raw(1));
    let material_id = MaterialId::from_slot(0);
    let shape_id = BlockId::from_raw(2);
    let positions = vec![
        Vector3::new(-NIF_HALF_SIZE, 0.0, -NIF_HALF_SIZE),
        Vector3::new(NIF_HALF_SIZE, 0.0, -NIF_HALF_SIZE),
        Vector3::new(-NIF_HALF_SIZE, 0.0, NIF_HALF_SIZE),
        Vector3::new(NIF_HALF_SIZE, 0.0, NIF_HALF_SIZE),
    ];
    let normal = Vector3::new(0.0, -1.0, 0.0);
    let uvs = vec![
        Vector2 { x: 0.0, y: 0.0 },
        Vector2 { x: 1.0, y: 0.0 },
        Vector2 { x: 0.0, y: 1.0 },
        Vector2 { x: 1.0, y: 1.0 },
    ];
    let mesh = NifMesh {
        bounds: Aabb::from_positions(&positions),
        positions,
        normals: vec![normal; 4],
        tangents: Vec::new(),
        uvs,
        colors: Vec::new(),
        indices: vec![0, 1, 2, 1, 3, 2],
    };
    let shape = NifShape {
        name: "FixtureQuad".to_string(),
        local_transform: NifTransform {
            translation: Vector3::new(0.0, 0.0, lift),
            ..NifTransform::IDENTITY
        },
        world_transform: NifTransform::IDENTITY,
        mesh: Some(mesh_id),
        material: Some(material_id),
        properties: Vec::new(),
        has_vertex_colors: false,
        segments: Vec::new(),
    };
    let mut scene = NifScene::default();
    scene.roots.push(shape_id);
    scene.meshes.insert(mesh_id, mesh);
    scene.materials.insert(material_id, material);
    scene.shapes.insert(shape_id, shape);

    scene
}
