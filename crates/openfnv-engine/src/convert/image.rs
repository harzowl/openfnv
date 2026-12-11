//! DDS images to Bevy images with slot-aware colour spaces.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use openfnv_formats::asset::{AssetPath, AssetSource};
use openfnv_formats::dds::{DdsFormat, DdsImage};

use super::{AssetConversion, TextureCacheKey};

/// Shipped `iMaxAnisotropy` default for world textures.
const MAX_ANISOTROPY: u16 = 8;

/// How a texture is sampled.
///
/// The DDS container has no colour-space flag. The material slot decides
/// whether the stored bytes are sRGB-encoded colour or linear data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureUse {
    /// Base/diffuse colour, authored in sRGB.
    Colour,

    /// Tangent-space normals with gloss in alpha, authored linear.
    NormalGloss,

    /// Glow/emissive colour, authored in sRGB.
    Glow,

    /// Height or parallax data, authored linear.
    Height,

    /// Environment cube map, authored in sRGB.
    Environment,

    /// Environment reflection mask, authored linear.
    EnvironmentMask,

    /// Specular mask, authored linear.
    Specular,
}

impl TextureUse {
    /// Returns whether the slot is sampled as sRGB.
    ///
    /// Colour, glow, and environment art is authored in sRGB. Normal, gloss,
    /// height, mask, and specular data is linear. Alpha stays linear either
    /// way, which an RGBA format already provides.
    #[must_use]
    pub const fn is_srgb(self) -> bool {
        matches!(self, Self::Colour | Self::Glow | Self::Environment)
    }
}

impl AssetConversion {
    /// Loads and caches one texture, or returns `None` when it is unusable.
    pub(super) fn texture_handle(
        &mut self,
        path: &AssetPath,
        use_kind: TextureUse,
        source: &AssetSource,
        images: &mut Assets<Image>,
    ) -> Option<Handle<Image>> {
        let key = TextureCacheKey {
            path: path.clone(),
            use_kind,
        };

        if let Some(handle) = self.textures.get(&key) {
            return Some(handle.clone());
        }

        if self.missing_textures.contains(path) {
            return None;
        }

        let bytes =
            tracing::debug_span!("read_texture", path = %path).in_scope(|| source.open(path));
        let bytes = match bytes {
            Ok(Some(bytes)) => bytes,
            Ok(None) => {
                self.missing_textures.insert(path.clone());
                tracing::debug!(path = %path, "texture is absent; using the fallback material");
                return None;
            }
            Err(error) => {
                warn!(path = %path, %error, "texture could not be read");
                return None;
            }
        };

        let image =
            tracing::debug_span!("parse_dds", path = %path).in_scope(|| DdsImage::parse(&bytes));
        let image = match image {
            Ok(image) => image,
            Err(error) => {
                warn!(path = %path, %error, "texture is not a supported DDS");
                return None;
            }
        };

        let converted = tracing::debug_span!(
            "upload_image",
            path = %path,
            use_kind = ?use_kind
        )
        .in_scope(|| image_from_dds(&image, use_kind));
        let handle = images.add(converted?);
        self.textures.insert(key, handle.clone());

        Some(handle)
    }

    /// Returns the mean alpha of a normal map's specular mask.
    ///
    /// The alpha channel carries the authored specular strength. The smallest
    /// mip level already averages the image, so decoding it costs almost
    /// nothing and gives a stable per-material mask strength.
    pub(super) fn normal_mask_mean(
        &mut self,
        path: &AssetPath,
        source: &AssetSource,
    ) -> Option<f32> {
        if let Some(mean) = self.normal_masks.get(path) {
            return *mean;
        }

        let mean = source
            .open(path)
            .ok()
            .flatten()
            .and_then(|bytes| DdsImage::parse(&bytes).ok())
            .and_then(|image| image.alpha_mean());
        self.normal_masks.insert(path.clone(), mean);

        mean
    }
}

/// Converts a decoded DDS image to a Bevy image with the right colour space.
///
/// Every decoded RGBA8 level is kept in file order. The texture format tags
/// colour slots as sRGB and data slots as linear; alpha is never converted.
#[must_use]
pub fn image_from_dds(image: &DdsImage, use_kind: TextureUse) -> Option<Image> {
    let (format, data, mip_levels) = image_data(image, use_kind)?;
    let extent = Extent3d {
        width: image.width,
        height: image.height,
        depth_or_array_layers: 1,
    };
    let mut converted = Image::new_uninit(
        extent,
        TextureDimension::D2,
        format,
        RenderAssetUsages::default(),
    );
    converted.data = Some(data);
    converted.texture_descriptor.mip_level_count = mip_levels;

    // NIF UVs routinely leave [0, 1] and expect tiling; the engine default
    // clamps, which smears the edge texels across the surface.
    converted.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        address_mode_w: ImageAddressMode::Repeat,
        anisotropy_clamp: MAX_ANISOTROPY,
        ..ImageSamplerDescriptor::linear()
    });

    Some(converted)
}

/// Returns the upload format, bytes, and mip count for one image.
fn image_data(image: &DdsImage, use_kind: TextureUse) -> Option<(TextureFormat, Vec<u8>, u32)> {
    if let Some(format) = direct_format(image, use_kind) {
        let data = concat_levels(image.levels.iter().map(|level| level.data.as_slice()));
        let mip_levels = u32::try_from(image.levels.len()).ok()?;

        return Some((format, data, mip_levels));
    }

    let levels = tracing::debug_span!("decode_dds", format = ?image.format)
        .in_scope(|| image.decode_rgba8());
    let data = concat_levels(levels.iter().map(|level| level.data.as_slice()));
    let format = if use_kind.is_srgb() {
        TextureFormat::Rgba8UnormSrgb
    } else {
        TextureFormat::Rgba8Unorm
    };
    let mip_levels = u32::try_from(levels.len()).ok()?;

    Some((format, data, mip_levels))
}

/// Concatenates mip levels into one tightly packed upload buffer.
fn concat_levels<'a>(levels: impl Iterator<Item = &'a [u8]>) -> Vec<u8> {
    let levels: Vec<&[u8]> = levels.collect();
    let total = levels.iter().map(|level| level.len()).sum();
    let mut data = Vec::with_capacity(total);

    for level in levels {
        data.extend_from_slice(level);
    }

    data
}

/// Returns the GPU format when the stored bytes can be uploaded unchanged.
fn direct_format(image: &DdsImage, use_kind: TextureUse) -> Option<TextureFormat> {
    let compressed = matches!(
        image.format,
        DdsFormat::Bc1 | DdsFormat::Bc2 | DdsFormat::Bc3
    );

    if compressed && (!image.width.is_multiple_of(4) || !image.height.is_multiple_of(4)) {
        return None;
    }

    let srgb = use_kind.is_srgb();
    let direct = match image.format {
        DdsFormat::Bc1 => {
            if srgb {
                TextureFormat::Bc1RgbaUnormSrgb
            } else {
                TextureFormat::Bc1RgbaUnorm
            }
        }
        DdsFormat::Bc2 => {
            if srgb {
                TextureFormat::Bc2RgbaUnormSrgb
            } else {
                TextureFormat::Bc2RgbaUnorm
            }
        }
        DdsFormat::Bc3 => {
            if srgb {
                TextureFormat::Bc3RgbaUnormSrgb
            } else {
                TextureFormat::Bc3RgbaUnorm
            }
        }
        DdsFormat::Rgba8 => {
            if srgb {
                TextureFormat::Rgba8UnormSrgb
            } else {
                TextureFormat::Rgba8Unorm
            }
        }
        DdsFormat::Bgra8 => {
            if srgb {
                TextureFormat::Bgra8UnormSrgb
            } else {
                TextureFormat::Bgra8Unorm
            }
        }
        DdsFormat::Bgr8 | DdsFormat::Rgb8 => return None,
    };

    Some(direct)
}
