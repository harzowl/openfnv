//! Bevy asset conversion from extracted scene data.

use crate::math::shader_vec4;
use openfnv_core::{Direction, Offset, Position, Rgba};

use crate::Vertex;
use crate::material::RenderMaterial;
use crate::material::world::{CoverageMode, WorldAlphaPolicy, WorldMaterial};
use crate::scene::mesh::{insert_vec4_attribute, triangle_mesh};
use crate::scene::world::{SceneMesh, TerrainSurface};
use crate::state::{BlendMode, Compare, CullMode, ShaderModel};
use crate::terrain::material::{
    ATTRIBUTE_TERRAIN_WEIGHTS_0, ATTRIBUTE_TERRAIN_WEIGHTS_1, ATTRIBUTE_TERRAIN_WEIGHTS_2,
    ATTRIBUTE_TERRAIN_WEIGHTS_3,
};
use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::{Mesh, MeshVertexAttribute};
use bevy::pbr::StandardMaterial;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, Face, TextureDimension, TextureFormat};
use openfnv_formats_dds::{Dds, PixelFormat};

impl SceneMesh {
    /// Builds one Bevy mesh from extracted vertices.
    ///
    /// Returns `None` when the mesh has no vertices or no triangles.
    pub(crate) fn bevy_mesh(&self) -> Option<Mesh> {
        let mut mesh = mesh_from_vertices(&self.vertices, &self.indices, |color| color)?;

        if let Some(terrain) = &self.terrain {
            let vertex_count = self.vertices.len();

            insert_terrain_weight_channel(
                &mut mesh,
                ATTRIBUTE_TERRAIN_WEIGHTS_0,
                terrain,
                vertex_count,
                0,
            );
            insert_terrain_weight_channel(
                &mut mesh,
                ATTRIBUTE_TERRAIN_WEIGHTS_1,
                terrain,
                vertex_count,
                4,
            );
            insert_terrain_weight_channel(
                &mut mesh,
                ATTRIBUTE_TERRAIN_WEIGHTS_2,
                terrain,
                vertex_count,
                8,
            );
            insert_terrain_weight_channel(
                &mut mesh,
                ATTRIBUTE_TERRAIN_WEIGHTS_3,
                terrain,
                vertex_count,
                12,
            );
        }

        Some(mesh)
    }
}

/// Inserts one packed four-layer terrain weight channel into a mesh.
fn insert_terrain_weight_channel(
    mesh: &mut Mesh,
    attribute: MeshVertexAttribute,
    terrain: &TerrainSurface,
    vertex_count: usize,
    offset: usize,
) {
    let channel = terrain_weight_channel(terrain, vertex_count, offset);

    insert_vec4_attribute(mesh, attribute, &channel);
}

/// Packs one four-layer terrain weight channel for every vertex.
fn terrain_weight_channel(
    terrain: &TerrainSurface,
    vertex_count: usize,
    offset: usize,
) -> Vec<Vec4> {
    let layer_count = terrain.layers.len();

    (0..vertex_count)
        .map(|vertex| {
            let layer_weight = |component: usize| {
                let layer = offset + component;

                if layer < layer_count {
                    terrain
                        .weights
                        .get(vertex * layer_count + layer)
                        .copied()
                        .unwrap_or(0.0)
                } else {
                    0.0
                }
            };

            shader_vec4(
                layer_weight(0),
                layer_weight(1),
                layer_weight(2),
                layer_weight(3),
            )
        })
        .collect()
}

/// Builds one Bevy mesh from world-space vertices and triangle indices.
///
/// `color` rewrites each vertex colour, letting the sky bake a palette or drop
/// a mask channel the host cannot use. Returns `None` when the mesh has no
/// vertices or no triangles.
pub(crate) fn mesh_from_vertices(
    vertices: &[Vertex],
    indices: &[u32],
    color: impl Fn(Rgba) -> Rgba,
) -> Option<Mesh> {
    if vertices.is_empty() || indices.is_empty() {
        return None;
    }

    let positions: Vec<Vec3> = vertices
        .iter()
        .map(|vertex| to_bevy(vertex.position))
        .collect();
    let normals: Vec<Vec3> = vertices
        .iter()
        .map(|vertex| to_bevy_direction(vertex.normal))
        .collect();
    let uvs: Vec<Vec2> = vertices
        .iter()
        .map(|vertex| Vec2::new(vertex.uv.x, vertex.uv.y))
        .collect();
    let colors: Vec<Vec4> = vertices
        .iter()
        .map(|vertex| color(vertex.color))
        .map(|value| shader_vec4(value.red, value.green, value.blue, value.alpha))
        .collect();

    Some(triangle_mesh(positions, normals, uvs, colors, indices))
}

/// Returns an empty triangle-list mesh with default render asset usage.
pub(crate) fn triangle_mesh_shell() -> Mesh {
    crate::scene::mesh::triangle_list_mesh()
}

impl SceneMesh {
    /// Builds an empty scene mesh carrying one NIF material for asset conversion.
    pub(crate) fn from_material(material: RenderMaterial, textured: bool) -> Self {
        Self::builder()
            .vertices(Vec::new())
            .indices(Vec::new())
            .material(material)
            .texture(textured.then_some(0))
            .build()
    }
}

/// Resolves one actor mesh texture path, honouring an eye-colour override.
pub(crate) fn resolve_actor_texture_path<'a>(
    mesh: &'a openfnv_formats_nif::Mesh,
    eye_texture: Option<&'a str>,
    face_part: bool,
) -> Option<&'a str> {
    let is_eye = face_part
        && mesh
            .name
            .as_deref()
            .is_some_and(|name| name.to_ascii_lowercase().contains("eye"));

    if is_eye && let Some(path) = eye_texture {
        return Some(path);
    }

    mesh.material
        .textures
        .as_ref()?
        .paths
        .iter()
        .find(|path| !path.is_empty())
        .map(String::as_str)
}

/// Loads one archive texture into the Bevy image store.
pub(crate) fn load_texture_handle(
    source: &openfnv_assets::AssetSource,
    path: &str,
    images: &mut Assets<Image>,
) -> Option<Handle<Image>> {
    let bytes = source.read_archive_path(path)?;
    let dds = Dds::from_shared_bytes(bytes).ok()?;
    let image = image_from_dds(&dds)?;

    Some(images.add(image))
}

impl SceneMesh {
    /// Builds a world material from extracted render state.
    ///
    /// Texture handles are passed separately so a prepared mesh can name its
    /// texture by index before the images are uploaded. The returned material
    /// starts with coverage off; the scene streamer applies the live renderer
    /// setting before adding it to the assets.
    pub(crate) fn world_material(&self, textures: &[Option<Handle<Image>>]) -> WorldMaterial {
        let state = &self.material.state;
        let base_color = if self.texture.is_none() && self.material.has_texture_path() {
            let color = self.material.missing_texture_color;

            Color::srgba_u8(color.red, color.green, color.blue, color.alpha)
        } else {
            Color::WHITE
        };
        let mut material = StandardMaterial {
            base_color,
            base_color_texture: self.texture.and_then(|index| textures.get(index)?.clone()),
            unlit: matches!(state.shader, ShaderModel::Unlit),
            perceptual_roughness: 1.0,
            metallic: 0.0,
            reflectance: 0.0,
            cull_mode: cull_mode(&self.material),
            double_sided: matches!(state.cull, CullMode::None),
            ..StandardMaterial::default()
        };
        material.alpha_mode = self.material.alpha_mode();

        let policy = WorldAlphaPolicy {
            behavior: crate::material::world::WorldAlphaBehavior {
                blend: !matches!(self.material.state.blend, BlendMode::Opaque),
                alpha_test: self.material.state.alpha_test.map(|test| test.function),
            },
            coverage: self.material.coverage_mode(),
        };

        WorldMaterial::new(material, policy)
    }
}

impl RenderMaterial {
    /// Maps NIF alpha state onto the inner standard material uniform.
    ///
    /// An alpha test keeps `AlphaMode::Mask` so its cutoff reaches the shader.
    /// `WorldMaterial` chooses the actual blend or mask pipeline from the NIF
    /// flags; a tested, blended material keeps both the cutoff and the blend.
    pub(crate) fn alpha_mode(&self) -> AlphaMode {
        if let Some(test) = self.state.alpha_test {
            return AlphaMode::Mask(test.threshold.normalized());
        }

        if matches!(self.state.blend, BlendMode::Opaque) {
            AlphaMode::Opaque
        } else {
            AlphaMode::Blend
        }
    }

    /// Selects the retail alpha-to-coverage behavior for one material.
    ///
    /// The retail path applies coverage to alpha-tested materials unless the NIF
    /// sets `No_Transparency_Multisampling`. With coverage active, comparisons
    /// that pass in the retail test draw coverage from fragment alpha, while the
    /// remaining comparisons draw nothing.
    pub(crate) fn coverage_mode(&self) -> CoverageMode {
        let Some(test) = self.state.alpha_test else {
            return CoverageMode::Off;
        };

        if self.multisampling.is_disabled() {
            return CoverageMode::Off;
        }

        if coverage_passes(test.function) {
            CoverageMode::Alpha
        } else {
            CoverageMode::Discard
        }
    }
}

/// Returns whether the retail alpha test passes under transparency multisampling.
fn coverage_passes(function: Compare) -> bool {
    matches!(
        function,
        Compare::Always | Compare::Greater | Compare::NotEqual | Compare::GreaterEqual
    )
}

/// Maps NIF cull state onto a Bevy face.
fn cull_mode(material: &RenderMaterial) -> Option<Face> {
    match material.state.cull {
        CullMode::None => None,
        CullMode::Back => Some(Face::Back),
        CullMode::Front => Some(Face::Front),
    }
}

/// Decodes DDS bytes into a Bevy image for a runtime UI or scene resource.
pub fn image_from_bytes(bytes: &[u8]) -> Option<Image> {
    let dds = Dds::from_bytes(bytes.to_vec()).ok()?;

    image_from_dds(&dds)
}

/// Decodes shared DDS bytes into a Bevy image without copying the payload.
pub fn image_from_shared_bytes(bytes: std::sync::Arc<[u8]>) -> Option<Image> {
    let dds = Dds::from_shared_bytes(bytes).ok()?;

    image_from_dds(&dds)
}

/// Converts one DDS texture to a Bevy image.
///
/// Keeps every mip level, expands 24-bit pixels to RGBA and samples with
/// repeat addressing. Colour textures are uploaded with sRGB decoding.
pub(crate) fn image_from_dds(dds: &Dds) -> Option<Image> {
    image_from_dds_format(dds, true)
}

/// Converts one DDS data texture to a linear Bevy image.
///
/// Normal maps and noise maps hold numeric data rather than display colour
/// and keep their stored channel values without sRGB decoding.
pub(crate) fn image_from_dds_linear(dds: &Dds) -> Option<Image> {
    image_from_dds_format(dds, false)
}

/// Converts one DDS texture with selectable sRGB sampling.
fn image_from_dds_format(dds: &Dds, srgb: bool) -> Option<Image> {
    let format = texture_format(dds.format(), srgb)?;

    if dds.levels().is_empty() {
        return None;
    }

    let mut data = Vec::new();

    for level in dds.levels() {
        let bytes = dds.data().get(level.offset..level.offset + level.size)?;

        if matches!(
            dds.format(),
            PixelFormat::Uncompressed { bytes_per_pixel: 3 }
        ) {
            for pixel in bytes.as_chunks::<3>().0 {
                data.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
            }
        } else {
            data.extend_from_slice(bytes);
        }
    }

    let mut image = Image::new_uninit(
        Extent3d {
            width: dds.width(),
            height: dds.height(),
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        format,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.mip_level_count = dds.levels().len() as u32;
    image.data = Some(data);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        address_mode_w: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..ImageSamplerDescriptor::default()
    });

    Some(image)
}

/// Maps a DDS pixel format onto a Bevy texture format.
///
/// Returns `None` for channel layouts Bevy cannot consume directly. `srgb`
/// selects sRGB sampling for colour textures; data textures stay linear.
fn texture_format(format: PixelFormat, srgb: bool) -> Option<TextureFormat> {
    match format {
        PixelFormat::Dxt1 => Some(if srgb {
            TextureFormat::Bc1RgbaUnormSrgb
        } else {
            TextureFormat::Bc1RgbaUnorm
        }),
        PixelFormat::Dxt3 => Some(if srgb {
            TextureFormat::Bc2RgbaUnormSrgb
        } else {
            TextureFormat::Bc2RgbaUnorm
        }),
        PixelFormat::Dxt5 => Some(if srgb {
            TextureFormat::Bc3RgbaUnormSrgb
        } else {
            TextureFormat::Bc3RgbaUnorm
        }),
        PixelFormat::Ati1 => Some(TextureFormat::Bc4RUnorm),
        PixelFormat::Ati2 => Some(TextureFormat::Bc5RgUnorm),
        PixelFormat::Uncompressed {
            bytes_per_pixel: 3 | 4,
        } => Some(if srgb {
            TextureFormat::Rgba8UnormSrgb
        } else {
            TextureFormat::Rgba8Unorm
        }),
        PixelFormat::Uncompressed { .. } => None,
    }
}

/// Swaps game Z-up axes into Bevy's Y-up frame.
fn game_to_bevy(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, z, -y)
}

/// Converts a game-space point to Bevy's Y-up frame.
///
/// The axis swap matches the one the physics world applies to Rapier.
pub(crate) fn to_bevy(point: Position) -> Vec3 {
    game_to_bevy(point.x, point.y, point.z)
}

/// Converts a game-space offset to Bevy's Y-up frame.
pub(crate) fn to_bevy_offset(offset: Offset) -> Vec3 {
    game_to_bevy(offset.x, offset.y, offset.z)
}

/// Converts a game-space direction to Bevy's Y-up frame.
pub(crate) fn to_bevy_direction(direction: Direction) -> Vec3 {
    game_to_bevy(direction.x, direction.y, direction.z)
}

/// Converts a Bevy Y-up direction back to game-space axes.
pub(crate) fn from_bevy_direction(direction: Vec3) -> Direction {
    Direction::new(direction.x, -direction.z, direction.y)
}
