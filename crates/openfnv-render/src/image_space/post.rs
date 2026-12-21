//! Full-screen HDR bloom and weather image-space post-processing.

use crate::math::shader_vec4;
use core::marker::PhantomData;

use bevy::asset::load_internal_asset;
use bevy::asset::uuid::Uuid;
use bevy::core_pipeline::FullscreenShader;
use bevy::core_pipeline::schedule::{Core3d, Core3dSystems};
use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use bevy::render::extract_component::{
    ExtractComponent, ExtractComponentPlugin, UniformComponentPlugin,
};
use bevy::render::render_resource::binding_types::{sampler, texture_2d, uniform_buffer};
use bevy::render::render_resource::{
    BindGroupLayoutDescriptor, BindGroupLayoutEntries, CachedRenderPipelineId, ColorTargetState,
    ColorWrites, FragmentState, RenderPipelineDescriptor, Sampler, SamplerBindingType,
    ShaderStages, ShaderType, SpecializedRenderPipeline, SpecializedRenderPipelines, TextureFormat,
    TextureSampleType,
};
use bevy::render::renderer::RenderDevice;
use bevy::render::view::ExtractedView;
use bevy::render::{GpuResourceAppExt, Render, RenderApp, RenderStartup, RenderSystems};
use bevy::shader::Shader;
use openfnv_settings::{Debug, Graphics};

use crate::image_space::bloom::{
    BLOOM_FORMAT, MAX_BLUR_RADIUS, MAX_HDR_EXPOSURE, MIN_HDR_EXPOSURE, bloom_sampler,
    prepare_image_space_targets,
};

/// Asset handle for the bloom and image-space fragment shader.
const IMAGE_SPACE_SHADER_HANDLE: Handle<Shader> = Handle::Uuid(
    Uuid::from_u128(0x6A1E_2D4B_8C7F_4A90_B3D5_1F6E_9C20_7E41),
    PhantomData,
);

/// Clamped HDR exposure bounds for the final combine.
///
/// The two debug settings stay independent; this owner clamps them at the uniform boundary.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ExposureBounds {
    /// Smallest allowed exposure multiplier.
    min: f32,

    /// Largest allowed exposure multiplier.
    max: f32,
}

impl ExposureBounds {
    /// Clamps the minimum and orders the maximum against it.
    fn new(min: f32, max: f32) -> Self {
        let min = min.max(0.01);
        let max = max.max(min);

        Self { min, max }
    }
}

/// Per-frame bloom and cinematic grade values sent to the full-screen passes.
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

    /// Bright clamp, bright scale, blur radius and average luminance clamp.
    pub bloom: Vec4,

    /// Target luminance, exposure combine enable, eye adaptation speed and
    /// frame seconds.
    pub hdr: Vec4,

    /// Minimum exposure, maximum exposure and two unused values.
    pub exposure: Vec4,
}

impl Default for ImageSpaceUniform {
    fn default() -> Self {
        Self {
            tint: crate::math::vec4_rgb(1.0, 1.0, 1.0),
            fade: crate::math::vec4_rgb(1.0, 1.0, 1.0),
            cinematic: Vec4::from_array([1.0, 0.5, 1.0, 1.0]),
            enables: Vec4::ZERO,
            bloom: Vec4::from_array([0.225, 2.25, 7.0, 1.0]),
            hdr: Vec4::from_array([1.0, 0.0, 0.5, 0.0]),
            exposure: crate::math::vec4_xy(MIN_HDR_EXPOSURE, MAX_HDR_EXPOSURE),
        }
    }
}

impl ImageSpaceUniform {
    /// Builds the uniform from a resolved image-space look and graphics options.
    pub(crate) fn from_look(look: crate::image_space::ImageSpaceLook, graphics: &Graphics) -> Self {
        let enabled = |bit: u32| f32::from(u8::from(look.lighting.shader_constants & bit != 0));
        let bloom_mode = graphics.effects.auto_exposure || graphics.effects.bloom;
        let bright_scale = if bloom_mode {
            look.bloom.bright_scale
        } else {
            0.0
        };
        let hdr_enable = f32::from(u8::from(graphics.effects.auto_exposure));

        Self {
            tint: crate::math::vec4_rgba(
                look.color.tint.red,
                look.color.tint.green,
                look.color.tint.blue,
                look.color.tint.alpha,
            ),
            fade: crate::math::vec4_rgba(
                look.color.fade.red,
                look.color.fade.green,
                look.color.fade.blue,
                look.color.fade.alpha,
            ),
            cinematic: shader_vec4(
                look.grade.saturation,
                look.grade.contrast_pivot,
                look.grade.contrast,
                look.grade.brightness,
            ),
            enables: shader_vec4(enabled(0x1), enabled(0x2), enabled(0x4), enabled(0x8)),
            bloom: shader_vec4(
                look.bloom.bright_clamp,
                bright_scale,
                look.bloom.blur_radius.clamp(0.0, MAX_BLUR_RADIUS),
                look.exposure.upper_luminance_clamp,
            ),
            hdr: crate::math::vec4_xyz(
                look.exposure.target_luminance.max(1e-3),
                hdr_enable,
                look.exposure.eye_adapt_speed,
            ),
            exposure: crate::math::vec4_xy(MIN_HDR_EXPOSURE, MAX_HDR_EXPOSURE),
        }
    }

    /// Builds the uniform with optional debug overrides for the HDR inputs.
    pub(crate) fn from_look_with_debug(
        mut look: crate::image_space::ImageSpaceLook,
        graphics: &Graphics,
        debug: &Debug,
    ) -> Self {
        if debug.hdr_override {
            look.exposure.target_luminance = debug.hdr_target_luminance;
            look.exposure.upper_luminance_clamp = debug.hdr_upper_luminance_clamp;
            look.exposure.eye_adapt_speed = debug.hdr_eye_adapt_speed;
            look.bloom.bright_clamp = debug.hdr_bright_clamp;
            look.bloom.bright_scale = debug.hdr_bright_scale;
            look.bloom.blur_radius = debug.hdr_blur_radius;
        }

        let mut uniform = Self::from_look(look, graphics);

        if debug.hdr_override {
            uniform.set_exposure_bounds(ExposureBounds::new(
                debug.hdr_min_exposure,
                debug.hdr_max_exposure,
            ));
        }

        uniform
    }

    /// Sets the average luminance adaptation time for this frame.
    ///
    /// A negative value takes the current average without easing.
    pub(crate) fn set_adapt_seconds(&mut self, seconds: f32) {
        self.hdr.w = seconds;
    }

    /// Sets the HDR exposure bounds used by the final combine.
    pub(crate) fn set_exposure_bounds(&mut self, bounds: ExposureBounds) {
        self.exposure = crate::math::vec4_xy(bounds.min, bounds.max);
    }
}

/// One pass in the bloom and image-space chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ImageSpacePass {
    /// Converts the linear scene target to stored values and downsamples it.
    DownsampleScene,

    /// Downsamples one stored-value bloom level.
    Downsample,

    /// Adapts the 1x1 average luminance from the smallest bloom level.
    Average,

    /// Builds the bright-pass vertical blur.
    BrightBlur,

    /// Blurs the bright pass horizontally.
    Blur,

    /// Combines scene and bloom, applies the grade and returns linear values.
    Final,
}

impl ImageSpacePass {
    /// Returns the fragment shader entry point for this pass.
    pub(crate) const fn entry_point(self) -> &'static str {
        match self {
            Self::DownsampleScene => "downsample_scene",
            Self::Downsample => "downsample",
            Self::Average => "average",
            Self::BrightBlur => "bright_blur",
            Self::Blur => "blur",
            Self::Final => "fragment",
        }
    }

    /// Returns the output format for this pass.
    pub(crate) const fn target_format(self, view_format: TextureFormat) -> TextureFormat {
        match self {
            Self::Final => view_format,
            _ => BLOOM_FORMAT,
        }
    }
}

/// Specialized pixel pipelines for one camera view.
#[derive(Component, Clone, Copy)]
pub(crate) struct ImageSpacePipelines {
    /// First scene downsample, which converts linear samples to stored values.
    pub(crate) downsample_scene: CachedRenderPipelineId,

    /// Subsequent stored-value downsamples.
    pub(crate) downsample: CachedRenderPipelineId,

    /// Average luminance adaptation pass.
    pub(crate) average: CachedRenderPipelineId,

    /// Bright-pass vertical blur.
    pub(crate) bright_blur: CachedRenderPipelineId,

    /// Bright-pass horizontal blur.
    pub(crate) blur: CachedRenderPipelineId,

    /// Final combine and cinematic grade.
    pub(crate) final_pass: CachedRenderPipelineId,
}

/// Pipeline cache resource for the weather post-process chain.
#[derive(Resource)]
pub(crate) struct ImageSpacePipeline {
    /// Bind group layout shared by every view format.
    pub(crate) layout: BindGroupLayoutDescriptor,

    /// Linear sampler shared by every pass.
    pub(crate) sampler: Sampler,

    /// Shared fullscreen triangle vertex shader.
    fullscreen_shader: FullscreenShader,
}

/// Render target format of one specialized image-space pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct PassTargetFormat {
    /// Render target texture format of the pass.
    format: TextureFormat,
}

impl PassTargetFormat {
    /// Builds the target format for one pass.
    #[must_use]
    const fn new(format: TextureFormat) -> Self {
        Self { format }
    }

    /// Returns the render target texture format.
    #[must_use]
    const fn format(self) -> TextureFormat {
        self.format
    }
}

/// Per-view specialized pipeline key.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ImageSpacePipelineKey {
    /// Render target format of the pass being specialized.
    target_format: PassTargetFormat,

    /// Pass variant selecting the fragment entry point.
    pass: ImageSpacePass,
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
                entry_point: Some(key.pass.entry_point().into()),
                targets: vec![Some(ColorTargetState {
                    format: key.target_format.format(),
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
                ..default()
            }),
            ..default()
        }
    }
}

/// Registers the weather image-space post-processing chain.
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
            .init_resource::<crate::image_space::bloom::ImageSpaceAverages>()
            .add_systems(RenderStartup, init_image_space_pipeline)
            .add_systems(
                Render,
                (prepare_image_space_pipelines, prepare_image_space_targets)
                    .chain()
                    .in_set(RenderSystems::PrepareBindGroups),
            )
            .add_systems(
                Core3d,
                crate::image_space::pass::image_space_pass.in_set(Core3dSystems::PostProcess),
            );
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
                texture_2d(TextureSampleType::Float { filterable: true }),
            ),
        ),
    );
    let sampler = render_device.create_sampler(&bloom_sampler());

    commands.insert_resource(ImageSpacePipeline {
        layout,
        sampler,
        fullscreen_shader: fullscreen_shader.clone(),
    });
}

/// Specializes a pipeline for one pass and target format.
fn specialize_pass(
    pipelines: &mut SpecializedRenderPipelines<ImageSpacePipeline>,
    pipeline_cache: &bevy::render::render_resource::PipelineCache,
    pipeline: &ImageSpacePipeline,
    pass: ImageSpacePass,
    target_format: TextureFormat,
) -> CachedRenderPipelineId {
    pipelines.specialize(
        pipeline_cache,
        pipeline,
        ImageSpacePipelineKey {
            target_format: PassTargetFormat::new(pass.target_format(target_format)),
            pass,
        },
    )
}

/// Specializes every pass pipeline for one target format.
fn specialize_pipelines(
    pipelines: &mut SpecializedRenderPipelines<ImageSpacePipeline>,
    pipeline_cache: &bevy::render::render_resource::PipelineCache,
    pipeline: &ImageSpacePipeline,
    target_format: TextureFormat,
) -> ImageSpacePipelines {
    let mut specialize =
        |pass| specialize_pass(pipelines, pipeline_cache, pipeline, pass, target_format);

    ImageSpacePipelines {
        downsample_scene: specialize(ImageSpacePass::DownsampleScene),
        downsample: specialize(ImageSpacePass::Downsample),
        average: specialize(ImageSpacePass::Average),
        bright_blur: specialize(ImageSpacePass::BrightBlur),
        blur: specialize(ImageSpacePass::Blur),
        final_pass: specialize(ImageSpacePass::Final),
    }
}

/// Per-view components read while specializing image-space pipelines.
#[derive(QueryData)]
#[query_data(mutable)]
struct ImageSpacePipelineView {
    /// View entity receiving specialized pipelines.
    entity: Entity,

    /// Extracted view supplying the target format.
    view: &'static ExtractedView,

    /// Existing specialized pipelines replaced when already present.
    existing: Option<&'static mut ImageSpacePipelines>,
}

/// Specializes all bloom and grade pipelines for every camera view.
fn prepare_image_space_pipelines(
    mut commands: Commands,
    pipeline_cache: Res<bevy::render::render_resource::PipelineCache>,
    mut pipelines: ResMut<SpecializedRenderPipelines<ImageSpacePipeline>>,
    pipeline: Res<ImageSpacePipeline>,
    mut views: Query<ImageSpacePipelineView, With<ImageSpaceUniform>>,
) {
    for mut view in &mut views {
        let entity = view.entity;
        let ids = specialize_pipelines(
            &mut pipelines,
            &pipeline_cache,
            &pipeline,
            view.view.target_format,
        );

        if let Some(existing) = view.existing.as_mut() {
            **existing = ids;
        } else {
            commands.entity(entity).insert(ids);
        }
    }
}
