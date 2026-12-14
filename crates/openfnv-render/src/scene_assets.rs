//! Bevy asset conversion from extracted scene data.

use crate::material::RenderMaterial;
use crate::sky::Sky;
use crate::state::{BlendMode, CullMode, ShaderModel};
use crate::world_scene::SceneMesh;
use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use bevy::pbr::StandardMaterial;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, Face, TextureDimension, TextureFormat};
use openfnv_formats_dds::{Dds, PixelFormat};

/// Rows in the sky gradient.
const SKY_ROWS: u32 = 256;

/// Builds one Bevy mesh from extracted vertices.
///
/// Returns `None` when the mesh has no vertices or no triangles.
pub(crate) fn mesh_from_scene(scene: &SceneMesh) -> Option<Mesh> {
    if scene.vertices.is_empty() || scene.indices.is_empty() {
        return None;
    }

    let positions: Vec<[f32; 3]> = scene
        .vertices
        .iter()
        .map(|vertex| to_bevy(vertex.position))
        .collect();
    let normals: Vec<[f32; 3]> = scene
        .vertices
        .iter()
        .map(|vertex| to_bevy_direction(vertex.normal))
        .collect();
    let uvs: Vec<[f32; 2]> = scene.vertices.iter().map(|vertex| vertex.uv).collect();
    let colors: Vec<[f32; 4]> = scene.vertices.iter().map(|vertex| vertex.color).collect();

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(scene.indices.clone()));

    Some(mesh)
}

/// Builds a standard material from extracted render state.
///
/// Texture handles are passed separately so a prepared mesh can name its
/// texture by index before the images are uploaded.
pub(crate) fn material_from_scene(
    scene: &SceneMesh,
    textures: &[Option<Handle<Image>>],
) -> StandardMaterial {
    let state = &scene.material.state;
    let mut material = StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: scene.texture.and_then(|index| textures.get(index)?.clone()),
        unlit: matches!(state.shader, ShaderModel::Unlit),
        perceptual_roughness: 1.0,
        metallic: 0.0,
        reflectance: 0.0,
        cull_mode: cull_mode(&scene.material),
        double_sided: matches!(state.cull, CullMode::None),
        ..StandardMaterial::default()
    };
    material.alpha_mode = alpha_mode(&scene.material);
    material
}

/// Maps NIF blend and alpha-test state onto a Bevy alpha mode.
///
/// Blending takes precedence over the alpha test.
fn alpha_mode(material: &RenderMaterial) -> AlphaMode {
    if !matches!(material.state.blend, BlendMode::Opaque) {
        return AlphaMode::Blend;
    }

    material.state.alpha_test.map_or(AlphaMode::Opaque, |test| {
        AlphaMode::Mask(f32::from(test.threshold) / 255.0)
    })
}

/// Maps NIF cull state onto a Bevy face.
fn cull_mode(material: &RenderMaterial) -> Option<Face> {
    match material.state.cull {
        CullMode::None => None,
        CullMode::Back => Some(Face::Back),
        CullMode::Front => Some(Face::Front),
    }
}

/// Converts one DDS texture to a Bevy image.
///
/// Keeps every mip level, expands 24-bit pixels to RGBA and samples with
/// repeat addressing.
pub(crate) fn image_from_dds(dds: &Dds) -> Option<Image> {
    let format = texture_format(dds.format())?;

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
/// Returns `None` for channel layouts Bevy cannot consume directly.
fn texture_format(format: PixelFormat) -> Option<TextureFormat> {
    match format {
        PixelFormat::Dxt1 => Some(TextureFormat::Bc1RgbaUnormSrgb),
        PixelFormat::Dxt3 => Some(TextureFormat::Bc2RgbaUnormSrgb),
        PixelFormat::Dxt5 => Some(TextureFormat::Bc3RgbaUnormSrgb),
        PixelFormat::Ati1 => Some(TextureFormat::Bc4RUnorm),
        PixelFormat::Ati2 => Some(TextureFormat::Bc5RgUnorm),
        PixelFormat::Uncompressed {
            bytes_per_pixel: 3 | 4,
        } => Some(TextureFormat::Rgba8UnormSrgb),
        PixelFormat::Uncompressed { .. } => None,
    }
}

/// Builds the vertical sky gradient as a Bevy image.
///
/// The top row is [`Sky::upper`], the bottom row [`Sky::lower`] and the
/// gradient passes through the horizon at the midpoint.
pub(crate) fn sky_image(sky: Sky) -> Image {
    let mut data = Vec::with_capacity((SKY_ROWS * 4) as usize);

    for row in 0..SKY_ROWS {
        let t = row as f32 / (SKY_ROWS - 1) as f32;
        let color = if t <= 0.5 {
            mix(sky.upper, sky.horizon, t * 2.0)
        } else {
            mix(sky.horizon, sky.lower, (t - 0.5) * 2.0)
        };

        data.extend_from_slice(&[srgb(color[0]), srgb(color[1]), srgb(color[2]), 255]);
    }

    let mut image = Image::new(
        Extent3d {
            width: 1,
            height: SKY_ROWS,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        address_mode_w: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..ImageSamplerDescriptor::default()
    });

    image
}

/// A one-pixel placeholder until the weather resolves.
pub(crate) fn placeholder_image() -> Image {
    Image::new(
        Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        vec![0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// Converts a game-space point to Bevy's Y-up frame.
///
/// The axis swap matches the one the physics world applies to Rapier.
pub(crate) fn to_bevy(point: [f32; 3]) -> [f32; 3] {
    [point[0], point[2], -point[1]]
}

/// Converts a game-space direction to Bevy's Y-up frame.
fn to_bevy_direction(direction: [f32; 3]) -> [f32; 3] {
    [direction[0], direction[2], -direction[1]]
}

/// Mixes two linear colours.
fn mix(left: [f32; 3], right: [f32; 3], t: f32) -> [f32; 3] {
    [
        left[0] * (1.0 - t) + right[0] * t,
        left[1] * (1.0 - t) + right[1] * t,
        left[2] * (1.0 - t) + right[2] * t,
    ]
}

/// Encodes one linear channel as sRGB.
fn srgb(value: f32) -> u8 {
    let value = value.clamp(0.0, 1.0);
    let encoded = if value <= 0.003_130_8 {
        value * 12.92
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    };

    (encoded * 255.0).round() as u8
}
