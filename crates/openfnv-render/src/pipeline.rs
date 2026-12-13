//! Cached render pipelines and wgpu state mapping.

use std::collections::HashMap;

use crate::state::{
    BlendFactor, BlendMode, ColorFormat, Compare, CullMode, DepthFormat, PipelineKey, ShaderModel,
};
use crate::vertex::Vertex;

/// The static mesh shader source.
const STATIC_SHADER: &str = include_str!("static.wgsl");

/// Maps a project blend factor to wgpu.
const fn blend_factor(factor: BlendFactor) -> wgpu::BlendFactor {
    match factor {
        BlendFactor::One => wgpu::BlendFactor::One,
        BlendFactor::Zero => wgpu::BlendFactor::Zero,
        BlendFactor::SourceColor => wgpu::BlendFactor::Src,
        BlendFactor::InverseSourceColor => wgpu::BlendFactor::OneMinusSrc,
        BlendFactor::DestinationColor => wgpu::BlendFactor::Dst,
        BlendFactor::InverseDestinationColor => wgpu::BlendFactor::OneMinusDst,
        BlendFactor::SourceAlpha => wgpu::BlendFactor::SrcAlpha,
        BlendFactor::InverseSourceAlpha => wgpu::BlendFactor::OneMinusSrcAlpha,
        BlendFactor::DestinationAlpha => wgpu::BlendFactor::DstAlpha,
        BlendFactor::InverseDestinationAlpha => wgpu::BlendFactor::OneMinusDstAlpha,
        BlendFactor::SourceAlphaSaturated => wgpu::BlendFactor::SrcAlphaSaturated,
        BlendFactor::Unknown { .. } => wgpu::BlendFactor::One,
    }
}

/// Maps a project compare function to wgpu.
const fn compare(compare: Compare) -> wgpu::CompareFunction {
    match compare {
        Compare::Always => wgpu::CompareFunction::Always,
        Compare::Less => wgpu::CompareFunction::Less,
        Compare::Equal => wgpu::CompareFunction::Equal,
        Compare::LessEqual => wgpu::CompareFunction::LessEqual,
        Compare::Greater => wgpu::CompareFunction::Greater,
        Compare::NotEqual => wgpu::CompareFunction::NotEqual,
        Compare::GreaterEqual => wgpu::CompareFunction::GreaterEqual,
        Compare::Never => wgpu::CompareFunction::Never,
    }
}

/// Maps a project cull mode to a wgpu face.
const fn cull_face(mode: CullMode) -> Option<wgpu::Face> {
    match mode {
        CullMode::None => None,
        CullMode::Back => Some(wgpu::Face::Back),
        CullMode::Front => Some(wgpu::Face::Front),
    }
}

/// Maps a project colour format to a wgpu format.
const fn color_format(format: ColorFormat) -> wgpu::TextureFormat {
    match format {
        ColorFormat::Rgba8Srgb => wgpu::TextureFormat::Rgba8UnormSrgb,
        ColorFormat::Bgra8Srgb => wgpu::TextureFormat::Bgra8UnormSrgb,
        ColorFormat::Rgba16Float => wgpu::TextureFormat::Rgba16Float,
    }
}

/// Maps a project depth format to a wgpu format.
const fn depth_format(format: DepthFormat) -> wgpu::TextureFormat {
    match format {
        DepthFormat::Depth32Float => wgpu::TextureFormat::Depth32Float,
    }
}

/// Pipelines cached by key for one target configuration.
pub struct PipelineCache {
    /// The compiled static shader.
    shader: wgpu::ShaderModule,

    /// The camera and lighting bind group layout.
    globals_layout: wgpu::BindGroupLayout,

    /// The diffuse texture bind group layout.
    texture_layout: wgpu::BindGroupLayout,

    /// The per-draw material bind group layout.
    material_layout: wgpu::BindGroupLayout,

    /// Ready pipelines.
    pipelines: HashMap<PipelineKey, wgpu::RenderPipeline>,
}

impl PipelineCache {
    /// Creates the shader and bind group layouts.
    #[must_use]
    pub fn new(device: &wgpu::Device) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("openfnv static"),
            source: wgpu::ShaderSource::Wgsl(STATIC_SHADER.into()),
        });
        let globals_layout = uniform_layout(
            device,
            "openfnv globals",
            wgpu::ShaderStages::VERTEX_FRAGMENT,
        );
        let texture_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("openfnv diffuse"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let material_layout =
            uniform_layout(device, "openfnv material", wgpu::ShaderStages::FRAGMENT);

        Self {
            shader,
            globals_layout,
            texture_layout,
            material_layout,
            pipelines: HashMap::new(),
        }
    }

    /// Returns the camera bind group layout.
    #[must_use]
    pub const fn globals_layout(&self) -> &wgpu::BindGroupLayout {
        &self.globals_layout
    }

    /// Returns the diffuse bind group layout.
    #[must_use]
    pub const fn texture_layout(&self) -> &wgpu::BindGroupLayout {
        &self.texture_layout
    }

    /// Returns the material bind group layout.
    #[must_use]
    pub const fn material_layout(&self) -> &wgpu::BindGroupLayout {
        &self.material_layout
    }

    /// Returns the cached pipeline for a key, building it once.
    pub fn get(&mut self, device: &wgpu::Device, key: PipelineKey) -> &wgpu::RenderPipeline {
        if !self.pipelines.contains_key(&key) {
            let pipeline = build_pipeline(
                device,
                key,
                &self.shader,
                [
                    &self.globals_layout,
                    &self.texture_layout,
                    &self.material_layout,
                ],
            );

            self.pipelines.insert(key, pipeline);
        }

        self.pipelines
            .get(&key)
            .expect("pipeline was just inserted")
    }
}

/// Builds one pipeline for a cache.
fn build_pipeline(
    device: &wgpu::Device,
    key: PipelineKey,
    shader: &wgpu::ShaderModule,
    layouts: [&wgpu::BindGroupLayout; 3],
) -> wgpu::RenderPipeline {
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("openfnv static layout"),
        bind_group_layouts: &layouts.map(Some),
        immediate_size: 0,
    });
    let blend = blend_state(key.state.blend);
    let entry_point = match key.state.shader {
        ShaderModel::Lit => "fs",
        ShaderModel::Unlit => "fs_unlit",
    };

    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("openfnv static pipeline"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs"),
            buffers: &[Some(Vertex::layout())],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            cull_mode: cull_face(key.state.cull),
            ..wgpu::PrimitiveState::default()
        },
        depth_stencil: Some(depth_state(&key)),
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(fragment_state(
            shader,
            entry_point,
            &[Some(wgpu::ColorTargetState {
                format: color_format(key.color_format),
                blend,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        )),
        multiview_mask: None,
        cache: None,
    })
}

/// Builds a fragment state for one colour target.
pub(crate) fn fragment_state<'a>(
    shader: &'a wgpu::ShaderModule,
    entry_point: &'a str,
    targets: &'a [Option<wgpu::ColorTargetState>],
) -> wgpu::FragmentState<'a> {
    wgpu::FragmentState {
        module: shader,
        entry_point: Some(entry_point),
        targets,
        compilation_options: wgpu::PipelineCompilationOptions::default(),
    }
}

/// Builds the blend state for a mode.
fn blend_state(mode: BlendMode) -> Option<wgpu::BlendState> {
    match mode {
        BlendMode::Opaque => None,
        BlendMode::Blend {
            source,
            destination,
        } => {
            let component = wgpu::BlendComponent {
                src_factor: blend_factor(source),
                dst_factor: blend_factor(destination),
                operation: wgpu::BlendOperation::Add,
            };

            Some(wgpu::BlendState {
                color: component,
                alpha: component,
            })
        }
    }
}

/// Builds the depth state for a key.
fn depth_state(key: &PipelineKey) -> wgpu::DepthStencilState {
    let compare_function = if key.state.depth.test {
        compare(key.state.depth.function)
    } else {
        wgpu::CompareFunction::Always
    };

    wgpu::DepthStencilState {
        format: depth_format(key.depth_format),
        depth_write_enabled: Some(key.state.depth.write),
        depth_compare: Some(compare_function),
        stencil: wgpu::StencilState::default(),
        bias: wgpu::DepthBiasState::default(),
    }
}

/// Creates a one-binding uniform buffer layout.
pub(crate) fn uniform_layout(
    device: &wgpu::Device,
    label: &str,
    visibility: wgpu::ShaderStages,
) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some(label),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    })
}
