//! Offscreen targets and the first frame renderer.

use std::collections::HashMap;

use wgpu::util::DeviceExt;

use crate::camera::Camera;
use crate::sky::{Sky, SkyPass};
use crate::{GpuMesh, GpuTexture, PipelineCache, PipelineKey};

/// The colour format of an offscreen target.
pub const TARGET_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// The depth format of an offscreen target.
pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// The colour used to clear a target.
const CLEAR_COLOR: wgpu::Color = wgpu::Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 1.0,
};

/// Camera and lighting data for one frame.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Globals {
    /// World-to-clip matrix.
    view_projection: [[f32; 4]; 4],

    /// Direction the light travels.
    light_direction: [f32; 4],

    /// Ambient light colour.
    ambient: [f32; 4],

    /// Directional light colour.
    sunlight: [f32; 4],
}

/// Per-draw material data.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct MaterialUniform {
    /// Alpha threshold and test flag, plus alignment padding.
    params: [f32; 4],
}

/// Camera, light and sky for one frame.
pub struct Frame<'a> {
    /// Camera for the frame.
    pub camera: &'a Camera,

    /// Direction the light travels.
    pub light_direction: [f32; 3],

    /// Weather sky, or no sky pass.
    pub sky: Option<Sky>,
}

/// One mesh ready to draw.
pub struct DrawCall<'a> {
    /// Uploaded geometry.
    pub mesh: &'a GpuMesh,

    /// Diffuse texture.
    pub texture: &'a GpuTexture,

    /// Pipeline state.
    pub key: PipelineKey,
}

/// An offscreen colour and depth target.
pub struct RenderTarget {
    /// Colour texture.
    color: wgpu::Texture,

    /// Colour view.
    view: wgpu::TextureView,

    /// Depth view.
    depth: wgpu::TextureView,

    /// Target width.
    width: u32,

    /// Target height.
    height: u32,
}

impl RenderTarget {
    /// Creates a target with a colour and depth attachment.
    #[must_use]
    pub fn new(device: &wgpu::Device, width: u32, height: u32) -> Self {
        let color = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("openfnv colour"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: TARGET_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let depth = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("openfnv depth"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let view = color.create_view(&wgpu::TextureViewDescriptor::default());
        let depth = depth.create_view(&wgpu::TextureViewDescriptor::default());

        Self {
            color,
            view,
            depth,
            width,
            height,
        }
    }

    /// Returns the target width.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Returns the target height.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Returns the colour view.
    #[must_use]
    pub const fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    /// Copies the target back to RGBA rows without padding.
    #[must_use]
    pub fn read(&self, device: &wgpu::Device, queue: &wgpu::Queue) -> Vec<u8> {
        let unpadded = self.width * 4;
        let alignment = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded = unpadded.div_ceil(alignment) * alignment;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("openfnv readback"),
            size: u64::from(padded) * u64::from(self.height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("openfnv readback"),
        });

        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &self.color,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: Some(self.height),
                },
            },
            wgpu::Extent3d {
                width: self.width,
                height: self.height,
                depth_or_array_layers: 1,
            },
        );
        queue.submit(Some(encoder.finish()));

        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});

        let _ = device.poll(wgpu::PollType::wait_indefinitely());

        let data = slice.get_mapped_range().expect("mapped readback");
        let mut pixels = Vec::with_capacity((unpadded * self.height) as usize);

        for row in 0..self.height {
            let start = (row * padded) as usize;
            pixels.extend_from_slice(&data[start..start + unpadded as usize]);
        }

        drop(data);
        buffer.unmap();
        pixels
    }
}

/// Draws meshes into a prepared render pass.
pub struct FrameRenderer {
    /// Cached pipelines.
    cache: PipelineCache,

    /// Camera uniform buffer.
    globals: wgpu::Buffer,

    /// Camera bind group.
    globals_bind_group: wgpu::BindGroup,

    /// Material bind groups by alpha-test threshold.
    materials: HashMap<u64, wgpu::BindGroup>,

    /// Sky gradient pass.
    sky: SkyPass,
}

impl FrameRenderer {
    /// Creates the frame renderer and its camera resources.
    #[must_use]
    pub fn new(device: &wgpu::Device) -> Self {
        let cache = PipelineCache::new(device);
        let globals = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("openfnv globals"),
            contents: bytemuck::bytes_of(&Globals {
                view_projection: identity(),
                light_direction: [0.0, 0.0, -1.0, 0.0],
                ambient: [0.25; 4],
                sunlight: [0.75; 4],
            }),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let globals_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("openfnv globals bind group"),
            layout: cache.globals_layout(),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals.as_entire_binding(),
            }],
        });

        Self {
            cache,
            globals,
            globals_bind_group,
            materials: HashMap::new(),
            sky: SkyPass::new(device),
        }
    }

    /// Writes the camera globals for one frame.
    pub fn prepare(
        &self,
        queue: &wgpu::Queue,
        camera: &Camera,
        light_direction: [f32; 3],
        sky: Option<Sky>,
    ) {
        let ambient = sky.map_or([0.25; 3], |sky| sky.ambient);
        let sunlight = sky.map_or([0.75; 3], |sky| sky.sunlight);
        let globals = Globals {
            view_projection: camera.view_projection(),
            light_direction: [
                light_direction[0],
                light_direction[1],
                light_direction[2],
                0.0,
            ],
            ambient: [ambient[0], ambient[1], ambient[2], 0.0],
            sunlight: [sunlight[0], sunlight[1], sunlight[2], 0.0],
        };

        queue.write_buffer(&self.globals, 0, bytemuck::bytes_of(&globals));
    }

    /// Writes the sky gradient for one frame.
    pub fn prepare_sky(&self, queue: &wgpu::Queue, camera: &Camera, sky: Sky) {
        self.sky.prepare(queue, camera, sky);
    }

    /// Draws the sky gradient with depth testing disabled.
    pub fn draw_sky(
        &mut self,
        device: &wgpu::Device,
        pass: &mut wgpu::RenderPass<'_>,
        format: wgpu::TextureFormat,
    ) {
        self.sky.draw(device, pass, format);
    }

    /// Encodes every draw into an existing render pass.
    pub fn draw(
        &mut self,
        device: &wgpu::Device,
        pass: &mut wgpu::RenderPass<'_>,
        draws: &[DrawCall<'_>],
    ) {
        for draw in draws {
            pass.set_pipeline(self.cache.get(device, draw.key));
            pass.set_bind_group(0, &self.globals_bind_group, &[]);

            let texture = draw.texture.bind_group(device, self.cache.texture_layout());
            pass.set_bind_group(1, texture, &[]);

            let material_key = material_key(draw.key);

            if !self.materials.contains_key(&material_key) {
                let material = material_bind_group(device, self.cache.material_layout(), draw.key);

                self.materials.insert(material_key, material);
            }

            pass.set_bind_group(2, &self.materials[&material_key], &[]);

            pass.set_vertex_buffer(0, draw.mesh.vertices().slice(..));
            pass.set_index_buffer(draw.mesh.indices().slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..draw.mesh.index_count(), 0, 0..1);
        }
    }
}

/// Draws meshes into an offscreen target.
pub struct Renderer {
    /// Shared frame state.
    frame: FrameRenderer,
}

impl Renderer {
    /// Creates the renderer and its camera resources.
    #[must_use]
    pub fn new(device: &wgpu::Device) -> Self {
        Self {
            frame: FrameRenderer::new(device),
        }
    }

    /// Renders a frame and leaves the result in the target.
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        target: &RenderTarget,
        frame: Frame<'_>,
        draws: &[DrawCall<'_>],
    ) {
        self.frame
            .prepare(queue, frame.camera, frame.light_direction, frame.sky);

        if let Some(sky) = frame.sky {
            self.frame.prepare_sky(queue, frame.camera, sky);
        }

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("openfnv frame"),
        });

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("openfnv frame"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target.view(),
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(CLEAR_COLOR),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &target.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            if frame.sky.is_some() {
                self.frame.draw_sky(device, &mut pass, TARGET_FORMAT);
            }

            self.frame.draw(device, &mut pass, draws);
        }

        queue.submit(Some(encoder.finish()));
    }
}

/// Returns the cache key for a material state.
fn material_key(key: PipelineKey) -> u64 {
    key.state
        .alpha_test
        .map_or(0, |test| u64::from(test.threshold) + 1)
}

/// Builds the per-draw material bind group.
fn material_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    key: PipelineKey,
) -> wgpu::BindGroup {
    let alpha = key.state.alpha_test;
    let uniform = MaterialUniform {
        params: [
            alpha.map_or(0.0, |test| f32::from(test.threshold) / 255.0),
            if alpha.is_some() { 1.0 } else { 0.0 },
            0.0,
            0.0,
        ],
    };
    let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("openfnv material"),
        contents: bytemuck::bytes_of(&uniform),
        usage: wgpu::BufferUsages::UNIFORM,
    });

    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("openfnv material bind group"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
    })
}

/// Returns an identity matrix.
fn identity() -> [[f32; 4]; 4] {
    [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}
