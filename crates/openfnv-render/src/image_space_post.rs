//! Full-screen weather tint and fade post-processing.

use core::marker::PhantomData;

use bevy::asset::load_internal_asset;
use bevy::asset::uuid::Uuid;
use bevy::core_pipeline::FullscreenShader;
use bevy::core_pipeline::schedule::{Core3d, Core3dSystems};
use bevy::prelude::*;
use bevy::render::extract_component::{
    ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin,
    UniformComponentPlugin,
};
use bevy::render::render_resource::binding_types::{sampler, texture_2d, uniform_buffer};
use bevy::render::render_resource::{
    BindGroup, BindGroupLayoutDescriptor, BindGroupLayoutEntries, CachedRenderPipelineId,
    ColorTargetState, ColorWrites, FragmentState, Operations, PipelineCache,
    RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor, Sampler,
    SamplerBindingType, SamplerDescriptor, ShaderStages, ShaderType, SpecializedRenderPipeline,
    SpecializedRenderPipelines, TextureFormat, TextureSampleType,
};
use bevy::render::renderer::{RenderContext, RenderDevice, ViewQuery};
use bevy::render::view::{ExtractedView, ViewTarget};
use bevy::render::{GpuResourceAppExt, Render, RenderApp, RenderStartup, RenderSystems};
use bevy::shader::Shader;

/// Asset handle for the tint/fade fragment shader.
const IMAGE_SPACE_SHADER_HANDLE: Handle<Shader> = Handle::Uuid(
    Uuid::from_u128(0x6A1E_2D4B_8C7F_4A90_B3D5_1F6E_9C20_7E41),
    PhantomData,
);

/// Per-frame cinematic grade values sent to the full-screen pass.
#[derive(Component, Clone, Copy, Debug, PartialEq, ExtractComponent, ShaderType)]
#[extract_app(RenderApp)]
pub(crate) struct ImageSpaceUniform {
    /// Display-space tint RGB and strength.
    pub tint: Vec4,

    /// Display-space fade RGB and strength.
    pub fade: Vec4,

    /// Saturation, contrast pivot, contrast and brightness.
    pub cinematic: Vec4,

    /// Enable bits for saturation, contrast, tint and brightness.
    pub enables: Vec4,
}

impl Default for ImageSpaceUniform {
    fn default() -> Self {
        Self {
            tint: Vec4::new(1.0, 1.0, 1.0, 0.0),
            fade: Vec4::new(1.0, 1.0, 1.0, 0.0),
            cinematic: Vec4::new(1.0, 0.5, 1.0, 1.0),
            enables: Vec4::ZERO,
        }
    }
}

impl ImageSpaceUniform {
    /// Builds the uniform from a resolved image-space look.
    pub(crate) fn from_look(look: crate::image_space::ImageSpaceLook) -> Self {
        let enabled = |bit: u32| f32::from(u8::from(look.shader_constants & bit != 0));

        Self {
            tint: Vec4::from_array(look.tint),
            fade: Vec4::from_array(look.fade),
            cinematic: Vec4::new(
                look.saturation,
                look.contrast_pivot,
                look.contrast,
                look.brightness,
            ),
            enables: Vec4::new(enabled(0x1), enabled(0x2), enabled(0x4), enabled(0x8)),
        }
    }
}

/// Pipeline cache resource for the weather post-process pass.
#[derive(Resource)]
struct ImageSpacePipeline {
    /// Bind group layout shared by every view format.
    layout: BindGroupLayoutDescriptor,

    /// Sampler used to read the main colour target.
    sampler: Sampler,

    /// Shared fullscreen triangle vertex shader.
    fullscreen_shader: FullscreenShader,
}

/// Per-view specialized pipeline key.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct ImageSpacePipelineKey {
    /// Render target format of the view being specialized.
    target_format: TextureFormat,
}

impl SpecializedRenderPipeline for ImageSpacePipeline {
    type Key = ImageSpacePipelineKey;

    fn specialize(&self, key: Self::Key) -> RenderPipelineDescriptor {
        RenderPipelineDescriptor {
            label: Some("weather image-space".into()),
            layout: vec![self.layout.clone()],
            vertex: self.fullscreen_shader.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: IMAGE_SPACE_SHADER_HANDLE,
                entry_point: Some("fragment".into()),
                targets: vec![Some(ColorTargetState {
                    format: key.target_format,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
                ..default()
            }),
            ..default()
        }
    }
}

/// Bind groups for both swap-chain textures and the prepared pipeline id.
#[derive(Component)]
struct ImageSpaceBindGroups {
    /// Source and destination pair for texture slot A.
    a: (bevy::render::render_resource::TextureViewId, BindGroup),

    /// Source and destination pair for texture slot B.
    b: (bevy::render::render_resource::TextureViewId, BindGroup),

    /// Specialized pipeline for the view target format.
    pipeline: CachedRenderPipelineId,
}

/// Registers the weather image-space post-processing pass.
pub(crate) struct ImageSpacePostPlugin;

impl Plugin for ImageSpacePostPlugin {
    fn build(&self, app: &mut App) {
        load_internal_asset!(
            app,
            IMAGE_SPACE_SHADER_HANDLE,
            "image_space.wesl",
            Shader::from_wesl
        );
        app.add_plugins((
            ExtractComponentPlugin::<ImageSpaceUniform>::default(),
            UniformComponentPlugin::<ImageSpaceUniform>::default(),
        ));

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        render_app
            .init_gpu_resource::<SpecializedRenderPipelines<ImageSpacePipeline>>()
            .add_systems(RenderStartup, init_image_space_pipeline)
            .add_systems(
                Render,
                (
                    prepare_image_space_pipelines,
                    prepare_image_space_bind_groups,
                )
                    .chain()
                    .in_set(RenderSystems::PrepareBindGroups),
            )
            .add_systems(Core3d, image_space_pass.in_set(Core3dSystems::PostProcess));
    }
}

/// Creates the shared layout, sampler and pipeline resource.
fn init_image_space_pipeline(
    mut commands: Commands,
    render_device: Res<RenderDevice>,
    fullscreen_shader: Res<FullscreenShader>,
) {
    let layout = BindGroupLayoutDescriptor::new(
        "weather image-space layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (
                texture_2d(TextureSampleType::Float { filterable: true }),
                sampler(SamplerBindingType::Filtering),
                uniform_buffer::<ImageSpaceUniform>(true),
            ),
        ),
    );
    let sampler = render_device.create_sampler(&SamplerDescriptor::default());

    commands.insert_resource(ImageSpacePipeline {
        layout,
        sampler,
        fullscreen_shader: fullscreen_shader.clone(),
    });
}

/// Specializes the pipeline for every camera view format.
fn prepare_image_space_pipelines(
    pipeline_cache: Res<PipelineCache>,
    mut pipelines: ResMut<SpecializedRenderPipelines<ImageSpacePipeline>>,
    pipeline: Res<ImageSpacePipeline>,
    views: Query<&ExtractedView, With<ImageSpaceUniform>>,
) {
    for view in &views {
        let target_format = view.target_format;
        let _ = pipelines.specialize(
            &pipeline_cache,
            &pipeline,
            ImageSpacePipelineKey { target_format },
        );
    }
}

/// Builds bind groups for the current pair of view textures.
fn prepare_image_space_bind_groups(
    mut commands: Commands,
    mut views: Query<(Entity, &ViewTarget, Option<&mut ImageSpaceBindGroups>), With<ExtractedView>>,
    pipeline: Res<ImageSpacePipeline>,
    pipeline_cache: Res<PipelineCache>,
    mut pipelines: ResMut<SpecializedRenderPipelines<ImageSpacePipeline>>,
    settings_uniforms: Res<ComponentUniforms<ImageSpaceUniform>>,
    render_device: Res<RenderDevice>,
) {
    let Some(settings_binding) = settings_uniforms.uniforms().binding() else {
        return;
    };

    for (entity, view_target, existing) in &mut views {
        let target_format = view_target.main_texture_format();
        let pipeline_id = pipelines.specialize(
            &pipeline_cache,
            &pipeline,
            ImageSpacePipelineKey { target_format },
        );
        let layout = pipeline_cache.get_bind_group_layout(&pipeline.layout);
        let create = |texture: &bevy::render::render_resource::TextureView| {
            (
                texture.id(),
                render_device.create_bind_group(
                    "weather image-space bind group",
                    &layout,
                    &bevy::render::render_resource::BindGroupEntries::sequential((
                        texture,
                        &pipeline.sampler,
                        settings_binding.clone(),
                    )),
                ),
            )
        };
        let main = view_target.main_texture_view();
        let other = view_target.main_texture_other_view();

        if let Some(mut bind_groups) = existing {
            if bind_groups.a.0 != main.id() {
                bind_groups.a = create(main);
            }

            if bind_groups.b.0 != other.id() {
                bind_groups.b = create(other);
            }

            bind_groups.pipeline = pipeline_id;
        } else {
            commands.entity(entity).insert(ImageSpaceBindGroups {
                a: create(main),
                b: create(other),
                pipeline: pipeline_id,
            });
        }
    }
}

/// Runs the full-screen tint and fade pass after the main 3D pass.
fn image_space_pass(
    view: ViewQuery<(
        &ViewTarget,
        &DynamicUniformIndex<ImageSpaceUniform>,
        &ImageSpaceBindGroups,
    )>,
    pipeline_cache: Res<PipelineCache>,
    mut ctx: RenderContext,
) {
    let (view_target, settings_index, bind_groups) = view.into_inner();
    let Some(pipeline) = pipeline_cache.get_render_pipeline(bind_groups.pipeline) else {
        return;
    };
    let post_process = view_target.post_process_write();
    let (_, bind_group) = if bind_groups.a.0 == post_process.source.id() {
        &bind_groups.a
    } else {
        &bind_groups.b
    };
    let mut pass = ctx
        .command_encoder()
        .begin_render_pass(&RenderPassDescriptor {
            label: Some("weather image-space pass"),
            color_attachments: &[Some(RenderPassColorAttachment {
                view: post_process.destination,
                depth_slice: None,
                resolve_target: None,
                ops: Operations::default(),
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, bind_group, &[settings_index.index()]);
    pass.draw(0..3, 0..1);
}
