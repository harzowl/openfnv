//! DDS images to Bevy images with slot-aware colour spaces.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use openfnv_formats::asset::{AssetPath, AssetSource};
use openfnv_formats::dds::DdsImage;

use super::{AssetConversion, TextureCacheKey};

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

        let bytes = match source.open(path) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => {
                warn!(path = %path, "texture is missing");
                return None;
            }
            Err(error) => {
                warn!(path = %path, %error, "texture could not be read");
                return None;
            }
        };

        let image = match DdsImage::parse(&bytes) {
            Ok(image) => image,
            Err(error) => {
                warn!(path = %path, %error, "texture is not a supported DDS");
                return None;
            }
        };

        let handle = images.add(image_from_dds(&image, use_kind)?);
        self.textures.insert(key, handle.clone());

        Some(handle)
    }
}

/// Converts a decoded DDS image to a Bevy image with the right colour space.
///
/// Every decoded RGBA8 level is kept in file order. The texture format tags
/// colour slots as sRGB and data slots as linear; alpha is never converted.
#[must_use]
pub fn image_from_dds(image: &DdsImage, use_kind: TextureUse) -> Option<Image> {
    let levels = image.decode_rgba8();
    let base = levels.first()?;
    let mut data = Vec::new();

    for level in &levels {
        data.extend_from_slice(&level.data);
    }

    let extent = Extent3d {
        width: base.width,
        height: base.height,
        depth_or_array_layers: 1,
    };
    let format = if use_kind.is_srgb() {
        TextureFormat::Rgba8UnormSrgb
    } else {
        TextureFormat::Rgba8Unorm
    };
    let mut converted = Image::new_uninit(
        extent,
        TextureDimension::D2,
        format,
        RenderAssetUsages::default(),
    );
    converted.data = Some(data);
    converted.texture_descriptor.mip_level_count = u32::try_from(levels.len()).ok()?;

    // NIF UVs routinely leave [0, 1] and expect tiling; the engine default
    // clamps, which smears the edge texels across the surface.
    converted.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        address_mode_w: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });

    Some(converted)
}
