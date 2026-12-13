//! DDS texture upload.

use std::borrow::Cow;
use std::sync::OnceLock;

use openfnv_formats_dds::{Dds, MipLevel, PixelFormat};

/// Bytes in one compressed block of a four-by-four texel group.
const BLOCK_EDGE: u32 = 4;

/// Returns the wgpu format for a DDS pixel format, when it can be sampled.
#[must_use]
pub fn texture_format(format: PixelFormat) -> Option<wgpu::TextureFormat> {
    match format {
        PixelFormat::Dxt1 => Some(wgpu::TextureFormat::Bc1RgbaUnormSrgb),
        PixelFormat::Dxt3 => Some(wgpu::TextureFormat::Bc2RgbaUnormSrgb),
        PixelFormat::Dxt5 => Some(wgpu::TextureFormat::Bc3RgbaUnormSrgb),
        PixelFormat::Ati1 => Some(wgpu::TextureFormat::Bc4RUnorm),
        PixelFormat::Ati2 => Some(wgpu::TextureFormat::Bc5RgUnorm),
        PixelFormat::Uncompressed {
            bytes_per_pixel: 3 | 4,
        } => Some(wgpu::TextureFormat::Rgba8UnormSrgb),
        PixelFormat::Uncompressed { .. } => None,
    }
}

/// Returns the mip levels that can be uploaded.
///
/// Compressed mips smaller than one four-by-four block or not block aligned
/// are dropped; their stored texels cannot be copied with a block-aligned
/// extent.
fn usable_levels(dds: &Dds, format: wgpu::TextureFormat) -> Vec<(u32, MipLevel)> {
    let compressed = needs_bc(format);

    dds.levels()
        .iter()
        .enumerate()
        .take_while(|(_, mip)| {
            !compressed || (mip.width % BLOCK_EDGE == 0 && mip.height % BLOCK_EDGE == 0)
        })
        .map(|(level, mip)| (level as u32, *mip))
        .collect()
}

/// Returns whether a wgpu format requires BC texture support.
const fn needs_bc(format: wgpu::TextureFormat) -> bool {
    matches!(
        format,
        wgpu::TextureFormat::Bc1RgbaUnormSrgb
            | wgpu::TextureFormat::Bc2RgbaUnormSrgb
            | wgpu::TextureFormat::Bc3RgbaUnormSrgb
            | wgpu::TextureFormat::Bc4RUnorm
            | wgpu::TextureFormat::Bc5RgUnorm
    )
}

/// Returns whether a DDS format expands to four bytes per pixel.
const fn expands_rgb(format: PixelFormat) -> bool {
    matches!(format, PixelFormat::Uncompressed { bytes_per_pixel: 3 })
}

/// One uploaded texture with its view and sampler.
pub struct GpuTexture {
    /// The texture resource.
    texture: wgpu::Texture,

    /// The default view.
    view: wgpu::TextureView,

    /// A repeat sampler.
    sampler: wgpu::Sampler,

    /// Cached diffuse bind group.
    bind_group: OnceLock<wgpu::BindGroup>,
}

impl GpuTexture {
    /// Uploads every mip level of a DDS texture.
    #[must_use]
    pub fn upload(device: &wgpu::Device, queue: &wgpu::Queue, dds: &Dds) -> Option<Self> {
        let format = texture_format(dds.format())?;

        if needs_bc(format)
            && !device
                .features()
                .contains(wgpu::Features::TEXTURE_COMPRESSION_BC)
        {
            return None;
        }

        let levels = usable_levels(dds, format);
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("dds texture"),
            size: wgpu::Extent3d {
                width: dds.width(),
                height: dds.height(),
                depth_or_array_layers: dds.depth(),
            },
            mip_level_count: levels.len() as u32,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });

        for (level, mip) in levels {
            write_mip(queue, &texture, dds, mip, level, format);
        }

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("dds sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..wgpu::SamplerDescriptor::default()
        });

        Some(Self {
            texture,
            view,
            sampler,
            bind_group: OnceLock::new(),
        })
    }

    /// Returns the cached bind group for the default view and sampler.
    #[must_use]
    pub fn bind_group(
        &self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
    ) -> &wgpu::BindGroup {
        self.bind_group.get_or_init(|| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("openfnv diffuse bind group"),
                layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&self.view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            })
        })
    }

    /// Returns the texture view.
    #[must_use]
    pub const fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    /// Returns the sampler.
    #[must_use]
    pub const fn sampler(&self) -> &wgpu::Sampler {
        &self.sampler
    }

    /// Returns the texture resource.
    #[must_use]
    pub const fn texture(&self) -> &wgpu::Texture {
        &self.texture
    }
}

/// Uploads one mip level.
fn write_mip(
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    dds: &Dds,
    mip: MipLevel,
    level: u32,
    format: wgpu::TextureFormat,
) {
    let source = &dds.data()[mip.offset..mip.offset + mip.size];
    let bytes: Cow<'_, [u8]> = if expands_rgb(dds.format()) {
        Cow::Owned(expand_rgb(source))
    } else {
        Cow::Borrowed(source)
    };
    let (stride, rows) = row_layout(mip.width, mip.height, format);
    let layout = wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(stride),
        rows_per_image: Some(rows),
    };

    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: level,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        &bytes,
        layout,
        wgpu::Extent3d {
            width: mip.width,
            height: mip.height,
            depth_or_array_layers: 1,
        },
    );
}

/// Returns the row stride and row count of one mip level.
fn row_layout(width: u32, height: u32, format: wgpu::TextureFormat) -> (u32, u32) {
    let (block_size, blocks) = match format {
        wgpu::TextureFormat::Bc1RgbaUnormSrgb | wgpu::TextureFormat::Bc4RUnorm => (8, true),
        wgpu::TextureFormat::Bc2RgbaUnormSrgb
        | wgpu::TextureFormat::Bc3RgbaUnormSrgb
        | wgpu::TextureFormat::Bc5RgUnorm => (16, true),
        _ => (4, false),
    };

    if blocks {
        (
            width.div_ceil(BLOCK_EDGE) * block_size,
            height.div_ceil(BLOCK_EDGE),
        )
    } else {
        (width * block_size, height)
    }
}

/// Expands three-byte-per-pixel RGB rows to RGBA.
fn expand_rgb(source: &[u8]) -> Vec<u8> {
    let mut expanded = Vec::with_capacity(source.len() / 3 * 4);

    for pixel in source.as_chunks::<3>().0 {
        expanded.extend_from_slice(pixel);
        expanded.push(0xff);
    }

    expanded
}
