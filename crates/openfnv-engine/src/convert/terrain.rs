//! Terrain cells to four Bevy quadrant meshes and blended landscape materials.

use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use openfnv_formats::esm::LandscapeLayer;
use openfnv_formats::nif::Vector3;
use openfnv_formats::terrain::{
    CELL_HALF_SIZE, CELL_SIZE, GridPoint, QUADRANT_SAMPLE_COUNT, QUADRANT_SAMPLE_SIDE,
    QUADRANT_STRIDE, Quadrant, SAMPLE_SPACING, Terrain, TerrainAlphaLayer, TerrainQuadrant,
};

use super::bevy_prelude::*;
use super::image::TextureUse;
use super::terrain_material::{TerrainExtension, TerrainMaterial, TerrainParams};
use super::{AssetConversion, LandscapeTextures, bounds_from_positions, to_bevy};

/// Number of times one landscape texture repeats across a cell edge.
///
/// The original maps a quadrant's sample index through
/// `4 / fLandTextureTilingMult`; the shipped default is 2, so a 33-sample
/// cell spans 16 repeats.
const LANDSCAPE_TILES_PER_CELL: f32 = 16.0;

/// Texture used when a quadrant has no base layer or a cell has no `LAND`.
pub const DEFAULT_LAND_TEXTURE: &str = "textures\\landscape\\DirtWasteland01.dds";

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

    /// The landscape material with its layer textures.
    pub material: Handle<TerrainMaterial>,

    /// The two weight textures owned by this quadrant's material.
    pub weights: Vec<Handle<Image>>,

    /// Bounds relative to the cell centre, in Bevy space.
    pub bounds: Aabb3d,
}

/// Four converted landscape quadrants, relative to the cell centre.
#[derive(Debug, Clone)]
pub struct ConvertedTerrain {
    /// One patch per visible quadrant, in quadrant order.
    pub quadrants: Vec<ConvertedQuadrant>,
}

/// Mutable asset collections used while converting terrain.
pub struct TerrainAssets<'a> {
    /// Mesh assets.
    pub meshes: &'a mut Assets<Mesh>,

    /// Landscape material assets.
    pub materials: &'a mut Assets<TerrainMaterial>,

    /// Image assets.
    pub images: &'a mut Assets<Image>,
}

impl AssetConversion {
    /// Converts terrain and its blended landscape layers.
    ///
    /// Quadrant vertices are relative to the cell centre, so the loader places
    /// the entity at that centre. Hidden quadrants from `XCLC` are skipped.
    pub fn convert_terrain(
        &mut self,
        terrain: &Terrain,
        textures: &LandscapeTextures,
        source: &AssetSource,
        hidden_quadrants: u32,
        assets: TerrainAssets<'_>,
    ) -> ConvertedTerrain {
        if terrain.heights.is_none() {
            return ConvertedTerrain {
                quadrants: Vec::new(),
            };
        }

        let TerrainAssets {
            meshes,
            materials,
            images,
        } = assets;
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
            .filter(|quadrant| !quadrant.quadrant.is_hidden(hidden_quadrants))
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

    /// Terrain material assets.
    materials: &'a mut Assets<TerrainMaterial>,

    /// Mesh assets.
    meshes: &'a mut Assets<Mesh>,

    /// Source for landscape textures.
    source: &'a AssetSource,
}

impl TerrainContext<'_> {
    /// Converts one quadrant, its layer textures, and its weight masks.
    fn quadrant(
        &mut self,
        quadrant: &TerrainQuadrant,
        terrain: &Terrain,
    ) -> Option<ConvertedQuadrant> {
        let (mesh, bounds) = build_quadrant(terrain, quadrant)?;
        let base_path = landscape_path(quadrant, self.textures).or_else(default_land_path);
        let layers = self.layer_weights(quadrant, base_path.as_ref());
        let weights_low = self.weight_texture(&layers, 0);
        let weights_high = self.weight_texture(&layers, 4);

        let base_color_texture = base_path.as_ref().and_then(|path| {
            self.conversion
                .texture_handle(path, TextureUse::Colour, self.source, self.images)
        });
        let layer_textures: Vec<Option<Handle<Image>>> = layers
            .iter()
            .take(6)
            .map(|(path, _)| {
                self.conversion
                    .texture_handle(path, TextureUse::Colour, self.source, self.images)
            })
            .collect();

        let layer_mask = (1u32 << layers.len().min(6) as u32) - 1;
        let params = TerrainParams {
            layer_mask,
            weight_span: QUADRANT_STRIDE as f32,
            weight_samples: QUADRANT_SAMPLE_SIDE as f32,
            padding: 0.0,
        };
        let extension = TerrainExtension {
            layer0: layer_textures.first().cloned().flatten(),
            layer1: layer_textures.get(1).cloned().flatten(),
            layer2: layer_textures.get(2).cloned().flatten(),
            layer3: layer_textures.get(3).cloned().flatten(),
            layer4: layer_textures.get(4).cloned().flatten(),
            layer5: layer_textures.get(5).cloned().flatten(),
            weights_low: Some(weights_low.clone()),
            weights_high: Some(weights_high.clone()),
            params,
        };

        let material = self.materials.add(TerrainMaterial {
            base: StandardMaterial {
                base_color_texture,
                metallic: 0.0,
                perceptual_roughness: 1.0,
                ..default()
            },
            extension,
        });

        Some(ConvertedQuadrant {
            quadrant: quadrant.quadrant,
            mesh: self.meshes.add(mesh),
            material,
            weights: vec![weights_low, weights_high],
            bounds,
        })
    }

    /// Resolves and merges the additional layers for one quadrant.
    ///
    /// The original merges layers that name the same texture and drops a layer
    /// that duplicates the base. The base keeps the remainder of the weights.
    fn layer_weights(
        &self,
        quadrant: &TerrainQuadrant,
        base: Option<&AssetPath>,
    ) -> Vec<(AssetPath, [f32; QUADRANT_SAMPLE_COUNT])> {
        let mut layers: Vec<(AssetPath, [f32; QUADRANT_SAMPLE_COUNT])> = Vec::new();

        for layer in &quadrant.alpha_layers {
            let Some(path) = self.layer_path(&layer.texture) else {
                continue;
            };

            if base == Some(&path) {
                continue;
            }

            let weights = vertex_weights(layer);

            if let Some((_, existing)) = layers.iter_mut().find(|(candidate, _)| *candidate == path)
            {
                for (total, value) in existing.iter_mut().zip(weights) {
                    *total += value;
                }
            } else if layers.len() < 6 {
                layers.push((path, weights));
            }
        }

        layers.retain(|(_, weights)| weights.iter().any(|weight| *weight > 0.0));

        layers
    }

    /// Resolves one `ATXT` texture path.
    fn layer_path(&self, layer: &LandscapeLayer) -> Option<AssetPath> {
        texture_path(self.textures, layer)
    }

    /// Builds one 17x17 weight texture for four layers starting at `first`.
    fn weight_texture(
        &mut self,
        layers: &[(AssetPath, [f32; QUADRANT_SAMPLE_COUNT])],
        first: usize,
    ) -> Handle<Image> {
        let side = QUADRANT_SAMPLE_SIDE as u32;
        let mut data = vec![0u8; (side * side * 4) as usize];

        for (slot, (_, weights)) in layers.iter().skip(first).take(4).enumerate() {
            for (pixel, weight) in weights.iter().enumerate() {
                data[pixel * 4 + slot] = (weight.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        }

        let mut image = Image::new(
            Extent3d {
                width: side,
                height: side,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::default(),
        );
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::ClampToEdge,
            address_mode_v: ImageAddressMode::ClampToEdge,
            address_mode_w: ImageAddressMode::ClampToEdge,
            ..ImageSamplerDescriptor::linear()
        });

        self.images.add(image)
    }
}

/// Resolves one landscape layer's texture path through the shared table.
fn texture_path(textures: &LandscapeTextures, layer: &LandscapeLayer) -> Option<AssetPath> {
    let path = textures.path(layer.texture)?;

    match AssetPath::texture(path) {
        Ok(path) => Some(path),
        Err(error) => {
            warn!(texture = path, %error, "landscape texture path is invalid");
            None
        }
    }
}

/// Resolves the base landscape texture path for one quadrant.
fn landscape_path(quadrant: &TerrainQuadrant, textures: &LandscapeTextures) -> Option<AssetPath> {
    texture_path(textures, &quadrant.base_texture?)
}

/// Returns the configured default landscape texture path.
fn default_land_path() -> Option<AssetPath> {
    match AssetPath::texture(DEFAULT_LAND_TEXTURE) {
        Ok(path) => Some(path),
        Err(error) => {
            warn!(texture = DEFAULT_LAND_TEXTURE, %error, "default landscape path is invalid");
            None
        }
    }
}

/// Expands one layer's sparse entries into the quadrant's 17x17 grid.
fn vertex_weights(layer: &TerrainAlphaLayer) -> [f32; QUADRANT_SAMPLE_COUNT] {
    let mut weights = [0.0; QUADRANT_SAMPLE_COUNT];

    for entry in &layer.weights {
        if let Some(weight) = weights.get_mut(entry.position as usize) {
            *weight = entry.weight;
        }
    }

    weights
}

/// Builds one 17x17 quadrant mesh in Bevy space.
fn build_quadrant(terrain: &Terrain, quadrant: &TerrainQuadrant) -> Option<(Mesh, Aabb3d)> {
    let start = quadrant.quadrant.start();
    let capacity = QUADRANT_SAMPLE_SIDE * QUADRANT_SAMPLE_SIDE;
    let mut positions = Vec::with_capacity(capacity);
    let mut normals = Vec::with_capacity(capacity);
    let mut uvs = Vec::with_capacity(capacity);
    let mut weight_uvs = Vec::with_capacity(capacity);
    let mut colors = Vec::with_capacity(capacity);

    for local_row in 0..QUADRANT_SAMPLE_SIDE {
        for local_column in 0..QUADRANT_SAMPLE_SIDE {
            let point = GridPoint::new(start.row + local_row, start.column + local_column);
            let sample = quadrant_sample(terrain, point, local_row, local_column)?;

            positions.push(sample.position);
            normals.push(sample.normal);
            uvs.push(sample.uv);
            weight_uvs.push(sample.weight_uv);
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
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, weight_uvs);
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

    /// Quadrant-local coordinate for the weight textures.
    weight_uv: [f32; 2],

    /// Vertex colour.
    color: [f32; 4],
}

/// Converts one grid sample into Bevy space.
fn quadrant_sample(
    terrain: &Terrain,
    point: GridPoint,
    local_row: usize,
    local_column: usize,
) -> Option<QuadrantSample> {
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
        weight_uv: [
            local_column as f32 / QUADRANT_STRIDE as f32,
            local_row as f32 / QUADRANT_STRIDE as f32,
        ],
        color: [color.red, color.green, color.blue, color.alpha],
    })
}

/// Builds the alternating-diagonal triangle list for one quadrant.
fn quadrant_indices() -> Vec<u32> {
    terrain_indices(QUADRANT_INTERVALS)
}

/// Builds a terrain grid's alternating-diagonal triangle list.
///
/// `intervals` is the number of squares along one side, so the vertex stride
/// is `intervals + 1`.
#[must_use]
pub fn terrain_indices(intervals: u32) -> Vec<u32> {
    let stride = intervals + 1;
    let mut indices = Vec::with_capacity(intervals as usize * intervals as usize * SQUARE_INDICES);

    for row in 0..intervals {
        for column in 0..intervals {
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
