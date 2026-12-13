//! Weather-derived sky colours and the gradient pass.

use std::collections::HashMap;

use openfnv_data::WeatherColor;
use openfnv_world::{CellHandle, World};
use wgpu::util::DeviceExt;

use crate::camera::{Camera, cross, normalize, subtract};
use crate::frame::DEPTH_FORMAT;
use crate::pipeline::uniform_layout;

/// Sky colours from the active weather, in linear RGB.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sky {
    /// Colour at the zenith.
    pub upper: [f32; 3],

    /// Colour at the horizon.
    pub horizon: [f32; 3],

    /// Colour below the horizon.
    pub lower: [f32; 3],

    /// Fog colour used for the clear fallback.
    pub fog: [f32; 3],
}

impl Default for Sky {
    fn default() -> Self {
        Self::neutral()
    }
}

impl Sky {
    /// Returns the neutral reference sky used when no weather resolves.
    #[must_use]
    pub fn neutral() -> Self {
        Self {
            upper: linear(0.55, 0.68, 0.82),
            horizon: linear(0.72, 0.80, 0.88),
            lower: linear(0.35, 0.38, 0.42),
            fog: linear(0.55, 0.68, 0.82),
        }
    }

    /// Resolves the day sky from the cell worldspace weather.
    #[must_use]
    pub fn for_cell(world: &World, cell: CellHandle) -> Option<Self> {
        let worldspace = world.cell(cell)?.worldspace()?;
        let climate = world.worldspace_data(worldspace)?.climate?;
        let weather = world.active_weather(world.form(climate)?)?;

        Some(Self {
            upper: color(weather.sky_upper.day()),
            horizon: color(weather.horizon.day()),
            lower: color(weather.sky_lower.day()),
            fog: color(weather.fog.day()),
        })
    }
}

/// Converts a weather colour into linear RGB.
fn color(value: WeatherColor) -> [f32; 3] {
    let [red, green, blue, _] = value.to_array();

    linear(
        f32::from(red) / 255.0,
        f32::from(green) / 255.0,
        f32::from(blue) / 255.0,
    )
}

/// Converts an sRGB triple into linear RGB.
fn linear(red: f32, green: f32, blue: f32) -> [f32; 3] {
    [channel(red), channel(green), channel(blue)]
}

/// Converts one sRGB channel into linear space.
fn channel(value: f32) -> f32 {
    if value <= 0.040_45 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_colours_are_linear() {
        let sky = Sky::neutral();

        assert!(sky.upper[2] > sky.upper[0]);
        assert!(sky.horizon[0] > sky.upper[0]);
        assert!(sky.lower[0] < sky.horizon[0]);
    }

    #[test]
    fn weather_colours_convert_from_srgb() {
        let value = WeatherColor {
            red: 255,
            green: 128,
            blue: 0,
            alpha: 0,
        };

        assert!((color(value)[0] - 1.0).abs() < 1e-6);
        assert!((color(value)[1] - 0.215_86).abs() < 1e-4);
        assert!(color(value)[2].abs() < 1e-6);
    }
}

/// Sky gradient data for one frame.
#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct SkyUniform {
    /// Colour at the zenith.
    upper: [f32; 4],

    /// Colour at the horizon.
    horizon: [f32; 4],

    /// Colour below the horizon.
    lower: [f32; 4],

    /// Camera forward direction.
    forward: [f32; 4],

    /// Camera right direction.
    right: [f32; 4],

    /// Camera up direction.
    up: [f32; 4],

    /// Tangent of half the vertical FOV and the aspect ratio.
    params: [f32; 4],
}

/// Sky gradient GPU resources.
pub(crate) struct SkyPass {
    /// Sky shader module.
    shader: wgpu::ShaderModule,

    /// Sky bind group layout.
    layout: wgpu::BindGroupLayout,

    /// Sky uniform buffer.
    buffer: wgpu::Buffer,

    /// Sky bind group.
    bind_group: wgpu::BindGroup,

    /// Pipelines per target colour format.
    pipelines: HashMap<wgpu::TextureFormat, wgpu::RenderPipeline>,
}

impl SkyPass {
    /// Creates the sky resources.
    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("openfnv sky shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("sky.wgsl").into()),
        });
        let layout = uniform_layout(device, "openfnv sky layout", wgpu::ShaderStages::FRAGMENT);
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("openfnv sky"),
            contents: bytemuck::bytes_of(&uniform(
                &Camera::new([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0),
                Sky::neutral(),
            )),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("openfnv sky bind group"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });

        Self {
            shader,
            layout,
            buffer,
            bind_group,
            pipelines: HashMap::new(),
        }
    }

    /// Writes the sky gradient for one frame.
    pub(crate) fn prepare(&self, queue: &wgpu::Queue, camera: &Camera, sky: Sky) {
        let uniform = uniform(camera, sky);

        queue.write_buffer(&self.buffer, 0, bytemuck::bytes_of(&uniform));
    }

    /// Draws the sky gradient with depth testing disabled.
    pub(crate) fn draw(
        &mut self,
        device: &wgpu::Device,
        pass: &mut wgpu::RenderPass<'_>,
        format: wgpu::TextureFormat,
    ) {
        if !self.pipelines.contains_key(&format) {
            let pipeline = pipeline(device, &self.shader, &self.layout, format);

            self.pipelines.insert(format, pipeline);
        }

        pass.set_pipeline(&self.pipelines[&format]);
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// Builds the sky uniform for one camera.
fn uniform(camera: &Camera, sky: Sky) -> SkyUniform {
    let back = normalize(subtract(camera.eye, camera.target));
    let right = normalize(cross(camera.up, back));
    let up = cross(back, right);

    SkyUniform {
        upper: [sky.upper[0], sky.upper[1], sky.upper[2], 1.0],
        horizon: [sky.horizon[0], sky.horizon[1], sky.horizon[2], 1.0],
        lower: [sky.lower[0], sky.lower[1], sky.lower[2], 1.0],
        forward: [-back[0], -back[1], -back[2], 0.0],
        right: [right[0], right[1], right[2], 0.0],
        up: [up[0], up[1], up[2], 0.0],
        params: [(camera.fov_y * 0.5).tan(), camera.aspect, 0.0, 0.0],
    }
}

/// Builds a sky pipeline for a target format.
fn pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("openfnv sky pipeline layout"),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });

    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("openfnv sky pipeline"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs"),
            buffers: &[],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(crate::pipeline::fragment_state(
            shader,
            "fs",
            &[Some(wgpu::ColorTargetState {
                format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        )),
        multiview_mask: None,
        cache: None,
    })
}
