//! Render-pass execution for the bloom chain and final image-space combine.

use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use bevy::render::extract_component::{ComponentUniforms, DynamicUniformIndex};
use bevy::render::render_resource::{
    BindGroupEntries, BindGroupLayout, BindingResource, Operations, PipelineCache,
    RenderPassColorAttachment, RenderPassDescriptor, RenderPipeline, Sampler, TextureView,
};
use bevy::render::renderer::{RenderContext, ViewQuery};
use bevy::render::view::ViewTarget;

use crate::image_space::bloom::{ImageSpaceAverages, ImageSpaceTargets};
use crate::image_space::post::{ImageSpacePipeline, ImageSpacePipelines, ImageSpaceUniform};

/// Bindings and dynamic uniform offset shared by every post-process pass.
///
/// This is the GPU binding boundary: Bevy's layout binds each texture view
/// and its sampler as separate entries.
struct PassBindings<'a> {
    /// Layout of the source, sampler, uniform and extra texture bindings.
    layout: &'a BindGroupLayout,

    /// Linear sampler used by bloom and scene sampling.
    sampler: &'a Sampler,

    /// Dynamic uniform buffer binding for the grade values.
    uniform: BindingResource<'a>,

    /// Dynamic offset of this view's uniform entry.
    offset: u32,
}

/// Resolved render pipelines for the passes ready to run this frame.
struct ResolvedPipelines<'a> {
    /// Pipeline that downsamples the scene texture into the first bloom level.
    ///
    /// Uses the scene colour layout rather than the stored-value layout of the
    /// later downsample passes.
    downsample_scene: &'a RenderPipeline,

    /// Stored-value downsampling.
    downsample: &'a RenderPipeline,

    /// Average luminance adaptation.
    average: &'a RenderPipeline,

    /// Bright-pass vertical blur.
    bright_blur: &'a RenderPipeline,

    /// Bright-pass horizontal blur.
    blur: &'a RenderPipeline,

    /// Final combine and cinema grade.
    final_pass: &'a RenderPipeline,
}

impl<'a> ResolvedPipelines<'a> {
    /// Resolves every pipeline or returns `None` until all are ready.
    fn resolve(cache: &'a PipelineCache, ids: &ImageSpacePipelines) -> Option<Self> {
        Some(Self {
            downsample_scene: cache.get_render_pipeline(ids.downsample_scene)?,
            downsample: cache.get_render_pipeline(ids.downsample)?,
            average: cache.get_render_pipeline(ids.average)?,
            bright_blur: cache.get_render_pipeline(ids.bright_blur)?,
            blur: cache.get_render_pipeline(ids.blur)?,
            final_pass: cache.get_render_pipeline(ids.final_pass)?,
        })
    }
}

/// Inputs identifying the view and uniform entry for the image-space pass.
#[derive(QueryData)]
pub(crate) struct ImageSpacePassInputs {
    /// Entity of the view being rendered.
    entity: Entity,

    /// View target whose texture is post-processed.
    view_target: &'static ViewTarget,

    /// Dynamic uniform index of this view's grade values.
    settings_index: &'static DynamicUniformIndex<ImageSpaceUniform>,
}

/// Components read from the current view during the image-space pass.
#[derive(QueryData)]
pub(crate) struct ImageSpacePassView {
    /// View entity, target and grade entry.
    inputs: ImageSpacePassInputs,

    /// Resolved render pipelines attached to the view.
    pipelines: &'static ImageSpacePipelines,

    /// Allocated bloom targets attached to the view.
    targets: &'static ImageSpaceTargets,
}

/// Runs the bloom chain and final grade after the main 3D pass.
pub(crate) fn image_space_pass(
    view: ViewQuery<ImageSpacePassView>,
    pipeline: Res<ImageSpacePipeline>,
    pipeline_cache: Res<PipelineCache>,
    settings_uniforms: Res<ComponentUniforms<ImageSpaceUniform>>,
    averages: Res<ImageSpaceAverages>,
    mut ctx: RenderContext,
) {
    let view = view.into_inner();
    let Some(pipelines) = ResolvedPipelines::resolve(&pipeline_cache, view.pipelines) else {
        return;
    };
    let Some(current_average) = averages.current(view.inputs.entity) else {
        return;
    };
    let Some(previous_average) = averages.previous(view.inputs.entity) else {
        return;
    };
    let Some(uniform) = settings_uniforms.uniforms().binding() else {
        return;
    };
    let layout = pipeline_cache.get_bind_group_layout(&pipeline.layout);
    let bindings = PassBindings {
        layout: &layout,
        sampler: &pipeline.sampler,
        uniform,
        offset: view.inputs.settings_index.index(),
    };
    let post_process = view.inputs.view_target.post_process_write();

    draw_bloom_chain(
        &mut ctx,
        &bindings,
        &pipelines,
        view.targets,
        post_process.source,
        current_average,
        previous_average,
    );
    draw_pass(
        &mut ctx,
        &bindings,
        pipelines.final_pass,
        post_process.source,
        &view.targets.horizontal.default_view,
        post_process.destination,
    );
}

/// Draws the downsample levels, average adaptation and two bright-pass blurs.
fn draw_bloom_chain(
    ctx: &mut RenderContext,
    bindings: &PassBindings<'_>,
    pipelines: &ResolvedPipelines<'_>,
    targets: &ImageSpaceTargets,
    scene: &TextureView,
    current_average: &TextureView,
    previous_average: &TextureView,
) {
    draw_downsample_chain(ctx, bindings, pipelines, targets, scene, current_average);
    draw_pass(
        ctx,
        bindings,
        pipelines.average,
        &targets.fourth_level.default_view,
        previous_average,
        current_average,
    );
    draw_pass(
        ctx,
        bindings,
        pipelines.bright_blur,
        &targets.first_level.default_view,
        current_average,
        &targets.vertical.default_view,
    );
    draw_pass(
        ctx,
        bindings,
        pipelines.blur,
        &targets.vertical.default_view,
        current_average,
        &targets.horizontal.default_view,
    );
}

/// Downsamples the scene through the four bloom levels.
fn draw_downsample_chain(
    ctx: &mut RenderContext,
    bindings: &PassBindings<'_>,
    pipelines: &ResolvedPipelines<'_>,
    targets: &ImageSpaceTargets,
    source: &TextureView,
    current_average: &TextureView,
) {
    draw_pass(
        ctx,
        bindings,
        pipelines.downsample_scene,
        source,
        current_average,
        &targets.first_level.default_view,
    );
    draw_pass(
        ctx,
        bindings,
        pipelines.downsample,
        &targets.first_level.default_view,
        current_average,
        &targets.second_level.default_view,
    );
    draw_pass(
        ctx,
        bindings,
        pipelines.downsample,
        &targets.second_level.default_view,
        current_average,
        &targets.third_level.default_view,
    );
    draw_pass(
        ctx,
        bindings,
        pipelines.downsample,
        &targets.third_level.default_view,
        current_average,
        &targets.fourth_level.default_view,
    );
}

/// Draws one full-screen post-process pass into `target`.
fn draw_pass(
    ctx: &mut RenderContext,
    bindings: &PassBindings<'_>,
    pipeline: &RenderPipeline,
    source: &TextureView,
    extra: &TextureView,
    target: &TextureView,
) {
    let bind_group = ctx.render_device().create_bind_group(
        "weather image-space bind group",
        bindings.layout,
        &BindGroupEntries::sequential((source, bindings.sampler, bindings.uniform.clone(), extra)),
    );
    let mut pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("weather image-space pass"),
        color_attachments: &[Some(RenderPassColorAttachment {
            view: target,
            depth_slice: None,
            resolve_target: None,
            ops: Operations::default(),
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_render_pipeline(pipeline);
    pass.set_bind_group(0, &bind_group, &[bindings.offset]);
    pass.draw(0..3, 0..1);
}
