//! Terrain cells to four Bevy quadrant meshes and landscape materials.

use openfnv_formats::nif::Vector3;
use openfnv_formats::terrain::{
    CELL_HALF_SIZE, CELL_SIZE, GridPoint, QUADRANT_SAMPLE_SIDE, QUADRANT_STRIDE, Quadrant,
    SAMPLE_SPACING, Terrain, TerrainQuadrant,
};

use super::bevy_prelude::*;
use super::image::TextureUse;
use super::{AssetConversion, LandscapeTextures, bounds_from_positions, to_bevy};

/// Number of times one landscape texture repeats across a cell edge.
///
/// One tile per 512 game units; a single tile per 4096-unit cell is visibly
/// stretched.
const LANDSCAPE_TILES_PER_CELL: f32 = 8.0;

/// Triangle count per quadrant square.
const SQUARE_INDICES: usize = 6;

/// Quadrant row and column limit, in sample intervals.
const QUADRANT_INTERVALS: u32 = QUADRANT_STRIDE as u32;

/// One converted landscape quadrant.
#[derive(Debug, Clone)]
pub struct ConvertedQuadrant {
    /// Which quarter of the cell this patch covers.
    pub quadrant: Quadrant,

    /// The shared GPU mesh.
    pub mesh: Handle<Mesh>,

    /// The shared landscape material.
    pub material: Handle<StandardMaterial>,

    /// Bounds relative to the cell centre, in Bevy space.
    pub bounds: Aabb3d,
}

/// Four converted landscape quadrants, relative to the cell centre.
#[derive(Debug, Clone)]
pub struct ConvertedTerrain {
    /// One patch per quadrant, in quadrant order. Empty without height data.
    pub quadrants: Vec<ConvertedQuadrant>,
}

impl AssetConversion {
    /// Converts terrain and its base landscape textures.
    ///
    /// Quadrant vertices are relative to the cell centre, so the loader places
    /// the entity at that centre.
    pub fn convert_terrain(
        &mut self,
        terrain: &Terrain,
        textures: &LandscapeTextures,
        source: &AssetSource,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        images: &mut Assets<Image>,
    ) -> ConvertedTerrain {
        if terrain.heights.is_none() {
            return ConvertedTerrain {
                quadrants: Vec::new(),
            };
        }

        let mut context = TerrainContext {
            conversion: self,
            textures,
            source,
            meshes,
            materials,
            images,
        };
        let quadrants = terrain
            .quadrants
            .iter()
            .filter_map(|quadrant| context.quadrant(quadrant, terrain))
            .collect();

        ConvertedTerrain { quadrants }
    }
}

/// Traversal state for one terrain conversion.
struct TerrainContext<'a> {
    /// Shared conversion caches.
    conversion: &'a mut AssetConversion,

    /// Resolved landscape texture paths.
    textures: &'a LandscapeTextures,

    /// Image assets.
    images: &'a mut Assets<Image>,

    /// Material assets.
    materials: &'a mut Assets<StandardMaterial>,

    /// Mesh assets.
    meshes: &'a mut Assets<Mesh>,

    /// Source for landscape textures.
    source: &'a AssetSource,
}

impl TerrainContext<'_> {
    /// Converts one quadrant and its base texture.
    fn quadrant(
        &mut self,
        quadrant: &TerrainQuadrant,
        terrain: &Terrain,
    ) -> Option<ConvertedQuadrant> {
        let (mesh, bounds) = build_quadrant(terrain, quadrant)?;
        let path = landscape_path(quadrant, self.textures);
        let material = self.material(path.as_ref());

        Some(ConvertedQuadrant {
            quadrant: quadrant.quadrant,
            mesh: self.meshes.add(mesh),
            material,
            bounds,
        })
    }

    /// Returns a cached landscape material for a base texture path.
    fn material(&mut self, path: Option<&AssetPath>) -> Handle<StandardMaterial> {
        let key = path.cloned();

        if let Some(handle) = self.conversion.terrain_materials.get(&key) {
            return handle.clone();
        }

        let base_color_texture = path.and_then(|path| {
            self.conversion
                .texture_handle(path, TextureUse::Colour, self.source, self.images)
        });
        let material = StandardMaterial {
            base_color_texture,
            metallic: 0.0,
            perceptual_roughness: 1.0,
            ..default()
        };
        let handle = self.materials.add(material);
        self.conversion
            .terrain_materials
            .insert(key, handle.clone());

        handle
    }
}

/// Resolves the base landscape texture path for one quadrant.
fn landscape_path(quadrant: &TerrainQuadrant, textures: &LandscapeTextures) -> Option<AssetPath> {
    let layer = quadrant.base_texture?;
    let path = textures.path(layer.texture)?;

    match AssetPath::texture(path) {
        Ok(path) => Some(path),
        Err(error) => {
            warn!(texture = path, %error, "landscape texture path is invalid");
            None
        }
    }
}

/// Builds one 17x17 quadrant mesh in Bevy space.
fn build_quadrant(terrain: &Terrain, quadrant: &TerrainQuadrant) -> Option<(Mesh, Aabb3d)> {
    let start = quadrant.quadrant.start();
    let capacity = QUADRANT_SAMPLE_SIDE * QUADRANT_SAMPLE_SIDE;
    let mut positions = Vec::with_capacity(capacity);
    let mut normals = Vec::with_capacity(capacity);
    let mut uvs = Vec::with_capacity(capacity);
    let mut colors = Vec::with_capacity(capacity);

    for local_row in 0..QUADRANT_SAMPLE_SIDE {
        for local_column in 0..QUADRANT_SAMPLE_SIDE {
            let point = GridPoint::new(start.row + local_row, start.column + local_column);
            let sample = quadrant_sample(terrain, point)?;

            positions.push(sample.position);
            normals.push(sample.normal);
            uvs.push(sample.uv);
            colors.push(sample.color);
        }
    }

    let bounds = bounds_from_positions(&positions);
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(quadrant_indices()));

    Some((mesh, bounds))
}

/// One converted terrain vertex.
struct QuadrantSample {
    /// Position relative to the cell centre.
    position: [f32; 3],

    /// Unit normal in Bevy space.
    normal: [f32; 3],

    /// Tiled texture coordinate.
    uv: [f32; 2],

    /// Vertex colour.
    color: [f32; 4],
}

/// Converts one grid sample into Bevy space.
fn quadrant_sample(terrain: &Terrain, point: GridPoint) -> Option<QuadrantSample> {
    let height = terrain.height_at(point)?;
    let normal = terrain.normal_at(point);
    let color = terrain.color_at(point);
    let cell_x = point.column as f32 * SAMPLE_SPACING;
    let cell_y = point.row as f32 * SAMPLE_SPACING;
    let local_x = cell_x - CELL_HALF_SIZE;
    let local_y = cell_y - CELL_HALF_SIZE;
    let tile = LANDSCAPE_TILES_PER_CELL / CELL_SIZE;
    let position = to_bevy(Vector3 {
        x: local_x,
        y: local_y,
        z: height,
    });
    let normal = to_bevy(Vector3 {
        x: normal.x,
        y: normal.y,
        z: normal.z,
    });

    Some(QuadrantSample {
        position: [position.x, position.y, position.z],
        normal: [normal.x, normal.y, normal.z],
        uv: [cell_x * tile, cell_y * tile],
        color: [color.red, color.green, color.blue, color.alpha],
    })
}

/// Builds the alternating-diagonal triangle list for one quadrant.
fn quadrant_indices() -> Vec<u32> {
    let stride = QUADRANT_SAMPLE_SIDE as u32;
    let mut indices = Vec::with_capacity(
        QUADRANT_INTERVALS as usize * QUADRANT_INTERVALS as usize * SQUARE_INDICES,
    );

    for row in 0..QUADRANT_INTERVALS {
        for column in 0..QUADRANT_INTERVALS {
            append_square(&mut indices, row * stride + column, stride, column + row);
        }
    }

    indices
}

/// Appends the two triangles of one square, alternating the diagonal.
fn append_square(indices: &mut Vec<u32>, top_left: u32, stride: u32, parity: u32) {
    let top_right = top_left + 1;
    let bottom_left = top_left + stride;
    let bottom_right = bottom_left + 1;

    if parity.is_multiple_of(2) {
        indices.extend_from_slice(&[
            top_left,
            top_right,
            bottom_right,
            top_left,
            bottom_right,
            bottom_left,
        ]);
    } else {
        indices.extend_from_slice(&[
            top_left,
            top_right,
            bottom_left,
            top_right,
            bottom_right,
            bottom_left,
        ]);
    }
}
