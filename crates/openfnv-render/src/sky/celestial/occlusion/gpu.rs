//! Render-world sun occlusion query pass and GPU readback.

use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use bevy::render::MainWorld;
use bevy::render::camera::ExtractedCamera;
use bevy::render::render_resource::{
    BindGroup, BindGroupEntries, Buffer, BufferDescriptor, BufferUsages, CommandEncoder,
    CompareFunction, DepthBiasState, DepthStencilState, FrontFace, MapMode, MultisampleState,
    PipelineLayoutDescriptor, PolygonMode, PrimitiveState, PrimitiveTopology, RawFragmentState,
    RawRenderPipelineDescriptor, RawVertexState, RenderPassDescriptor, RenderPipeline,
    ShaderModuleDescriptor, ShaderSource, ShaderStages, StencilState, StoreOp, TextureFormat,
};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery};
use bevy::render::view::{ExtractedView, Msaa, ViewDepthStencilTexture};
use wgpu::{QuerySet, QuerySetDescriptor, QueryType};

use super::{
    COUNTER_SIZE, FAILED_QUERY_PIXEL_COUNT, SunOcclusionResultSlot, SunOcclusionState, UNIFORM_SIZE,
};
use crate::bind_group_layout::uniform_entry;

/// Hardware query set and bind group for the sun occlusion pass.
struct SunOcclusionBindings {
    /// Hardware occlusion query set for the sun depth pass.
    query_set: QuerySet,

    /// Binding for the camera transform uniform.
    bind_group: BindGroup,
}

/// Readback scheduling state for the sun occlusion pass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct SunOcclusionPassState {
    /// Whether a submitted query result is ready to map.
    readback_ready: bool,
}

impl SunOcclusionPassState {
    /// Records that a query result was submitted and awaits mapping.
    fn arm_readback(&mut self) {
        self.readback_ready = true;
    }

    /// Returns whether a submitted result is ready to map.
    const fn readback_ready(self) -> bool {
        self.readback_ready
    }

    /// Clears the ready flag once mapping has begun.
    fn clear_readback(&mut self) {
        self.readback_ready = false;
    }
}

/// GPU resources used by the sun occlusion query pass.
#[derive(Resource)]
pub(super) struct SunOcclusionGpu {
    /// Camera transform, query-resolve and readback buffers.
    buffers: SunOcclusionBuffers,

    /// Hardware query set and camera uniform bind group.
    bindings: SunOcclusionBindings,

    /// Pipelines for 1, 2, 4 and 8 samples kept in named slots.
    pipelines: SunOcclusionPipelines,

    /// World transform extracted for the pending query.
    pending_request: Option<Mat4>,

    /// Readback scheduling state for the submitted query.
    state: SunOcclusionPassState,

    /// Shared slot receiving the mapped pixel count.
    result: SunOcclusionResultSlot,
}

impl SunOcclusionGpu {
    /// Returns the pipeline matching a view's multisample count.
    fn pipeline(&self, samples: u32) -> Option<&RenderPipeline> {
        match samples {
            1 => Some(&self.pipelines.single_sample),
            2 => Some(&self.pipelines.two_samples),
            4 => Some(&self.pipelines.four_samples),
            8 => Some(&self.pipelines.eight_samples),
            _ => None,
        }
    }
}

/// Depth-only sun query pipelines selected by view sample count.
struct SunOcclusionPipelines {
    /// One-sample pipeline for non-multisampled views.
    single_sample: RenderPipeline,

    /// Two-sample multisampled pipeline.
    two_samples: RenderPipeline,

    /// Four-sample multisampled pipeline.
    four_samples: RenderPipeline,

    /// Eight-sample multisampled pipeline.
    eight_samples: RenderPipeline,
}

/// Creates the query shader, buffers, bind group and multisample pipelines.
pub(super) fn init_sun_occlusion_gpu(
    mut commands: Commands,
    device: Res<RenderDevice>,
    result: Res<SunOcclusionResultSlot>,
) {
    let shader = device
        .wgpu_device()
        .create_shader_module(ShaderModuleDescriptor {
            label: Some("sun occlusion query shader"),
            source: ShaderSource::Wgsl(include_str!("sun_occlusion.wgsl").into()),
        });
    let query_set = device.wgpu_device().create_query_set(&QuerySetDescriptor {
        label: Some("sun occlusion query set"),
        ty: QueryType::Occlusion,
        count: 1,
    });
    let buffers = create_buffers(&device);
    let layout = create_layout(&device);
    let bind_group = device.create_bind_group(
        "sun occlusion query bind group",
        &layout,
        &BindGroupEntries::sequential((buffers.uniform.as_entire_binding(),)),
    );
    let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
        label: Some("sun occlusion query pipeline layout"),
        bind_group_layouts: &[Some(layout.value())],
        immediate_size: 0,
    });
    let pipelines = create_pipelines(&device, &shader, &pipeline_layout);

    commands.insert_resource(SunOcclusionGpu {
        buffers,
        bindings: SunOcclusionBindings {
            query_set,
            bind_group,
        },
        pipelines,
        pending_request: None,
        state: SunOcclusionPassState::default(),
        result: result.shared(),
    });
}

/// Uniform, query-resolve and readback buffers for the sun occlusion pass.
struct SunOcclusionBuffers {
    /// Camera transform uniform buffer written before each query draw.
    uniform: Buffer,

    /// Hardware query result resolved from the depth pass.
    resolve: Buffer,

    /// Mapped readback copy of the resolved query result.
    readback: Buffer,
}

/// Creates the uniform, query-resolve and readback buffers.
fn create_buffers(device: &RenderDevice) -> SunOcclusionBuffers {
    let uniform = device.create_buffer(&BufferDescriptor {
        label: Some("sun occlusion query uniform"),
        size: UNIFORM_SIZE,
        usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let resolve = device.create_buffer(&BufferDescriptor {
        label: Some("sun occlusion query resolve"),
        size: COUNTER_SIZE,
        usage: BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let readback = device.create_buffer(&BufferDescriptor {
        label: Some("sun occlusion query readback"),
        size: COUNTER_SIZE,
        usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    SunOcclusionBuffers {
        uniform,
        resolve,
        readback,
    }
}

/// Creates the camera uniform bind group layout.
fn create_layout(device: &RenderDevice) -> bevy::render::render_resource::BindGroupLayout {
    let entries = [uniform_entry(0, ShaderStages::VERTEX, None)];

    device.create_bind_group_layout("sun occlusion query layout", &entries)
}

/// Specializes the query pipeline for each supported sample count.
fn create_pipelines(
    device: &RenderDevice,
    shader: &bevy::render::render_resource::ShaderModule,
    layout: &bevy::render::render_resource::PipelineLayout,
) -> SunOcclusionPipelines {
    SunOcclusionPipelines {
        single_sample: create_pipeline(device, shader, layout, 1),
        two_samples: create_pipeline(device, shader, layout, 2),
        four_samples: create_pipeline(device, shader, layout, 4),
        eight_samples: create_pipeline(device, shader, layout, 8),
    }
}

/// Creates one depth-only sun query pipeline for a sample count.
fn create_pipeline(
    device: &RenderDevice,
    shader: &bevy::render::render_resource::ShaderModule,
    layout: &bevy::render::render_resource::PipelineLayout,
    sample_count: u32,
) -> RenderPipeline {
    device.create_render_pipeline(&RawRenderPipelineDescriptor {
        label: Some("sun occlusion query"),
        layout: Some(layout),
        vertex: RawVertexState {
            module: shader,
            entry_point: Some("vertex"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: PrimitiveState {
            topology: PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: FrontFace::Ccw,
            cull_mode: None,
            unclipped_depth: false,
            polygon_mode: PolygonMode::Fill,
            conservative: false,
        },
        depth_stencil: Some(DepthStencilState {
            format: TextureFormat::Depth32Float,
            depth_write_enabled: Some(false),
            depth_compare: Some(CompareFunction::GreaterEqual),
            stencil: StencilState::default(),
            bias: DepthBiasState::default(),
        }),
        multisample: MultisampleState {
            count: sample_count,
            mask: u64::MAX,
            alpha_to_coverage_enabled: false,
        },
        fragment: Some(RawFragmentState {
            module: shader,
            entry_point: Some("fragment"),
            compilation_options: Default::default(),
            targets: &[],
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// Extracts the pending sun query request into the render world.
pub(super) fn extract_sun_occlusion(
    mut main_world: ResMut<MainWorld>,
    mut gpu: ResMut<SunOcclusionGpu>,
) {
    let Some(mut state) = main_world.get_resource_mut::<SunOcclusionState>() else {
        return;
    };

    if let Some(request) = state.take_request() {
        gpu.pending_request = Some(request);
    }
}

/// Repacks a matrix into little-endian column-major shader uniform bytes.
fn matrix_bytes(matrix: Mat4) -> Vec<u8> {
    let mut bytes = vec![0u8; UNIFORM_SIZE as usize];

    for (index, value) in matrix.to_cols_array().into_iter().enumerate() {
        let offset = index * 4;
        bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
    }

    bytes
}

/// Per-view components read while rendering the sun occlusion query pass.
#[derive(QueryData)]
pub(super) struct SunOcclusionView {
    /// Extracted view supplying the projection and world matrices.
    extracted_view: &'static ExtractedView,

    /// Extracted camera supplying the optional viewport.
    camera: &'static ExtractedCamera,

    /// Active multisample state selecting the pipeline.
    msaa: &'static Msaa,

    /// View depth buffer tested by the occlusion query pass.
    depth_texture: &'static ViewDepthStencilTexture,
}

/// Renders the scaled sun quad against the view depth buffer and reads its count.
pub(super) fn render_sun_occlusion_query(
    view: ViewQuery<SunOcclusionView>,
    mut gpu: ResMut<SunOcclusionGpu>,
    queue: Res<RenderQueue>,
    mut ctx: RenderContext,
) {
    let Some(model) = gpu.pending_request.take() else {
        return;
    };

    let view = view.into_inner();
    let extracted_view = view.extracted_view;
    let camera = view.camera;
    let depth_texture = view.depth_texture;
    let Some(pipeline) = gpu.pipeline(view.msaa.samples()) else {
        fail_query(&gpu);

        return;
    };

    let clip_from_world = view_clip_from_world(
        extracted_view.clip_from_view,
        extracted_view.clip_from_world,
        extracted_view.world_from_view.to_matrix(),
    );
    let bytes = matrix_bytes(clip_from_world * model);
    queue.write_buffer(&gpu.buffers.uniform, 0, &bytes);

    draw_query(&mut ctx, &gpu, pipeline, camera, depth_texture);
    gpu.state.arm_readback();
}

/// Returns the view's clip-from-world matrix for the query pass.
///
/// The projection maps view space to clip space, so world-from-view is inverted first.
pub(super) fn view_clip_from_world(
    clip_from_view: Mat4,
    clip_from_world: Option<Mat4>,
    world_from_view: Mat4,
) -> Mat4 {
    clip_from_world.unwrap_or_else(|| clip_from_view * world_from_view.inverse())
}

/// Maps the readback buffer after the render graph submits its commands.
pub(super) fn map_sun_occlusion_readback(mut gpu: ResMut<SunOcclusionGpu>) {
    if !gpu.state.readback_ready() {
        return;
    }

    gpu.state.clear_readback();
    map_readback(&gpu);
}

/// Records the query render pass, resolves the query and copies its result.
fn draw_query(
    ctx: &mut RenderContext,
    gpu: &SunOcclusionGpu,
    pipeline: &RenderPipeline,
    camera: &ExtractedCamera,
    depth_texture: &ViewDepthStencilTexture,
) {
    let encoder = ctx.command_encoder();
    record_query_pass(encoder, gpu, pipeline, camera, depth_texture);
    encoder.resolve_query_set(&gpu.bindings.query_set, 0..1, &gpu.buffers.resolve, 0);
    encoder.copy_buffer_to_buffer(
        &gpu.buffers.resolve,
        0,
        &gpu.buffers.readback,
        0,
        COUNTER_SIZE,
    );
}

/// Begins one depth-only render pass and draws the six sun quad vertices.
fn record_query_pass(
    encoder: &mut CommandEncoder,
    gpu: &SunOcclusionGpu,
    pipeline: &RenderPipeline,
    camera: &ExtractedCamera,
    depth_texture: &ViewDepthStencilTexture,
) {
    let depth_attachment = depth_texture.attachment.get_attachment(StoreOp::Store);
    let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
        label: Some("sun occlusion query"),
        color_attachments: &[],
        depth_stencil_attachment: Some(depth_attachment),
        timestamp_writes: None,
        occlusion_query_set: Some(&gpu.bindings.query_set),
        multiview_mask: None,
    });
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, Some(&*gpu.bindings.bind_group), &[]);

    if let Some(viewport) = &camera.viewport {
        pass.set_viewport(
            viewport.physical_position.x as f32,
            viewport.physical_position.y as f32,
            viewport.physical_size.x as f32,
            viewport.physical_size.y as f32,
            viewport.depth.start,
            viewport.depth.end,
        );
        pass.set_scissor_rect(
            viewport.physical_position.x,
            viewport.physical_position.y,
            viewport.physical_size.x,
            viewport.physical_size.y,
        );
    }

    pass.begin_occlusion_query(0);
    pass.draw(0..6, 0..1);
    pass.end_occlusion_query();
}

/// Marks the outstanding query failed so the tracker can settle.
fn fail_query(gpu: &SunOcclusionGpu) {
    gpu.result.publish(FAILED_QUERY_PIXEL_COUNT);
}

/// Schedules a non-blocking map of the readback buffer.
fn map_readback(gpu: &SunOcclusionGpu) {
    let completion = gpu.result.clone();
    let readback = gpu.buffers.readback.clone();
    let mapping = readback.clone();
    let slice = mapping.slice(..);
    slice.map_async(MapMode::Read, move |result| {
        let count = if result.is_ok() {
            let count = readback_count(&readback);
            readback.unmap();

            count
        } else {
            FAILED_QUERY_PIXEL_COUNT
        };

        completion.publish(count);
    });
}

/// Reads the mapped eight-byte occlusion query result.
fn readback_count(readback: &Buffer) -> u32 {
    let mapped = readback.slice(..);
    let Ok(bytes) = mapped.get_mapped_range() else {
        return FAILED_QUERY_PIXEL_COUNT;
    };

    let Some(value) = bytes
        .get(..8)
        .and_then(|bytes| <[u8; 8]>::try_from(bytes).ok())
        .map(u64::from_le_bytes)
    else {
        return FAILED_QUERY_PIXEL_COUNT;
    };

    u32::try_from(value).unwrap_or(u32::MAX)
}
