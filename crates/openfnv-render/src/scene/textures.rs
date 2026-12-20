//! DDS image conversion, actor texture overrides and FaceGen skin modulation.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::{Assets, Color, Handle};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use openfnv_assets::AssetSource;
use openfnv_formats_dds::{Dds, PixelFormat, RgbaImage};
use openfnv_formats_facegen::EgtTexture;
use openfnv_formats_nif::Material;
use openfnv_models::ActorPartKind;

use crate::material::world::WorldMaterial;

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

    Some(image_with_data(
        dds.width(),
        dds.height(),
        format,
        dds.levels().len() as u32,
        data,
    ))
}

/// Builds one repeat-sampled Bevy image from packed texture bytes.
pub(crate) fn image_with_data(
    width: u32,
    height: u32,
    format: TextureFormat,
    mip_level_count: u32,
    data: Vec<u8>,
) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        format,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.mip_level_count = mip_level_count;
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

    image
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

/// Returns whether one NIF mesh names an eye shape.
pub(crate) fn is_eye_mesh(mesh: &openfnv_formats_nif::Mesh) -> bool {
    mesh.name
        .as_deref()
        .is_some_and(|name| name.to_ascii_lowercase().contains("eye"))
}

/// Returns whether a material carries the skin shader flag.
///
/// `BSShaderPPLightingProperty` flag bit `10` marks skin shapes whose race
/// body texture replaces the NIF material texture.
pub(crate) fn is_skin_material(material: &Material) -> bool {
    let flags = material
        .shader
        .as_ref()
        .map(|shader| shader.shader_flags)
        .or_else(|| {
            material
                .no_lighting
                .as_ref()
                .map(|property| property.shader_flags)
        })
        .unwrap_or(0);

    flags & (1 << 10) != 0
}

/// Resolves one actor mesh texture path, honouring race-part and eye overrides.
pub(crate) fn resolve_actor_texture_path<'a>(
    mesh: &'a openfnv_formats_nif::Mesh,
    kind: ActorPartKind,
    part_texture: Option<&'a str>,
    eye_texture: Option<&'a str>,
) -> Option<&'a str> {
    if kind == ActorPartKind::Face
        && is_eye_mesh(mesh)
        && let Some(path) = eye_texture
    {
        return Some(path);
    }

    let uses_part_texture = match kind {
        ActorPartKind::Head | ActorPartKind::Face | ActorPartKind::Hair => true,
        ActorPartKind::Body => is_skin_material(&mesh.material),
        ActorPartKind::Equipment | ActorPartKind::Weapon => false,
    };

    if uses_part_texture && let Some(path) = part_texture {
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

/// Cached decoded base textures used while composing modulated actor skin.
#[derive(Default)]
pub(crate) struct ActorTextureCache {
    /// Decoded base image or cached miss keyed by archive path.
    decoded: HashMap<String, Option<Arc<RgbaImage>>>,
}

impl ActorTextureCache {
    /// Loads and caches one decoded base texture image.
    fn base_image(&mut self, source: &AssetSource, path: &str) -> Option<Arc<RgbaImage>> {
        if let Some(cached) = self.decoded.get(path) {
            return cached.clone();
        }

        let image = read_texture_bytes(source, path)
            .and_then(|bytes| Dds::from_shared_bytes(bytes).ok())
            .and_then(|dds| dds.decode_base_rgba8().ok())
            .map(Arc::new);

        self.decoded.insert(path.to_string(), image.clone());

        image
    }
}

/// Loads one archive texture into the Bevy image store.
pub(crate) fn load_texture_handle(
    source: &AssetSource,
    path: &str,
    images: &mut Assets<Image>,
) -> Option<Handle<Image>> {
    let bytes = read_texture_bytes(source, path)?;
    let dds = Dds::from_shared_bytes(bytes).ok()?;
    let image = image_from_dds(&dds)?;

    Some(images.add(image))
}

/// Loads one actor texture, optionally multiplying it by a FaceGen modulation.
pub(crate) fn load_actor_texture_handle(
    source: &AssetSource,
    path: &str,
    modulation: Option<&EgtTexture>,
    cache: &mut ActorTextureCache,
    images: &mut Assets<Image>,
) -> Option<Handle<Image>> {
    let Some(modulation) = modulation else {
        return load_texture_handle(source, path, images);
    };
    let base = cache.base_image(source, path)?;
    let pixels = modulate_skin_pixels(&base, modulation);
    let image = image_with_data(
        base.width(),
        base.height(),
        TextureFormat::Rgba8UnormSrgb,
        1,
        pixels,
    );

    Some(images.add(image))
}

/// Multiplies one RGBA skin image by a FaceGen modulation texture.
///
/// TODO(#29): confirm modulation colour space and sampling against the retail oracle.
fn modulate_skin_pixels(base: &RgbaImage, modulation: &EgtTexture) -> Vec<u8> {
    let width = base.width() as usize;
    let height = base.height() as usize;
    let mut pixels = vec![0u8; base.pixels().len()];

    for y in 0..height {
        let v = (y as f32 + 0.5) / height as f32;

        for x in 0..width {
            let u = (x as f32 + 0.5) / width as f32;
            let factor = modulation.sample_at(u, v);
            let offset = (y * width + x) * 4;
            let source = &base.pixels()[offset..offset + 4];
            let destination = &mut pixels[offset..offset + 4];

            // Zero FaceGen EGT coordinates encode a neutral byte near 127,
            // so 127.5 keeps an unbiased modulation at unity.
            for channel in 0..3 {
                let value = f32::from(source[channel]) * f32::from(factor[channel]) / 127.5;

                destination[channel] = value.round().clamp(0.0, 255.0) as u8;
            }

            destination[3] = source[3];
        }
    }

    pixels
}

/// Reads one texture from an explicit archive path or the texture folder.
fn read_texture_bytes(source: &AssetSource, path: &str) -> Option<Arc<[u8]>> {
    source
        .read_archive_path(path)
        .or_else(|| source.read_texture(path))
}

/// Multiplies one material's base colour by an eight-bit tint.
pub(crate) fn tint_material(material: &mut WorldMaterial, color: openfnv_core::ByteRgba) {
    let base = material.base_mut();
    let current = base.base_color.to_srgba();

    base.base_color = Color::srgba(
        current.red * f32::from(color.red) / 255.0,
        current.green * f32::from(color.green) / 255.0,
        current.blue * f32::from(color.blue) / 255.0,
        current.alpha,
    );
}
