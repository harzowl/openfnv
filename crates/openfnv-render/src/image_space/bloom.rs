//! Bloom chain targets, average luminance textures and scheduling helpers.

use std::collections::HashMap;

use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, FilterMode, SamplerDescriptor, Texture, TextureDescriptor, TextureDimension,
    TextureFormat, TextureUsages, TextureView, TextureViewDescriptor,
};
use bevy::render::renderer::RenderDevice;
use bevy::render::texture::{CachedTexture, TextureCache};
use bevy::render::view::ViewTarget;

/// Downsample factor between consecutive bloom levels.
const BLOOM_DOWNSAMPLE: u32 = 4;

/// Largest blur radius the 15-tap shader supports.
pub(crate) const MAX_BLUR_RADIUS: f32 = 7.0;

/// Default largest HDR exposure multiplier applied to a dark view.
pub(crate) const MAX_HDR_EXPOSURE: f32 = 2.0;

/// Default smallest HDR exposure multiplier applied to a bright view.
pub(crate) const MIN_HDR_EXPOSURE: f32 = 0.5;

/// Maps the adapted average luminance to the HDR exposure multiplier.
#[cfg(test)]
#[must_use]
pub(crate) fn hdr_exposure(average: f32, target_luminance: f32) -> f32 {
    (target_luminance.max(1e-3) / average.max(1e-3)).clamp(MIN_HDR_EXPOSURE, MAX_HDR_EXPOSURE)
}

/// Smallest clamped average luminance length.
#[cfg(test)]
pub(crate) const MIN_LUMINANCE_LENGTH: f32 = 0.01;

/// Store format for the bloom chain; values remain gamma encoded.
pub(crate) const BLOOM_FORMAT: TextureFormat = TextureFormat::Rgba16Float;

/// Per-view intermediate textures for the bloom chain.
#[derive(Component)]
pub(crate) struct ImageSpaceTargets {
    /// First 4x downsample level, the largest.
    pub(crate) first_level: CachedTexture,

    /// Second 4x downsample level.
    pub(crate) second_level: CachedTexture,

    /// Third 4x downsample level.
    pub(crate) third_level: CachedTexture,

    /// Fourth and smallest 4x downsample level.
    pub(crate) fourth_level: CachedTexture,

    /// Bright-pass vertical blur at the first downsample size.
    pub(crate) vertical: CachedTexture,

    /// Bright-pass horizontal blur at the first downsample size.
    pub(crate) horizontal: CachedTexture,
}

/// Persistent ping-pong average brightness textures, one pair per camera view.
#[derive(Resource, Default)]
pub(crate) struct ImageSpaceAverages {
    /// Average texture pairs keyed by render-world view entity.
    entries: HashMap<Entity, AverageTargets>,
}

/// One view's pair of 1x1 average textures.
struct AverageTargets {
    /// First average texture kept alive for `view_a`.
    _texture_a: Texture,

    /// Second average texture kept alive for `view_b`.
    _texture_b: Texture,

    /// View of `texture_a`.
    view_a: TextureView,

    /// View of `texture_b`.
    view_b: TextureView,

    /// Index of the texture written this frame.
    written: usize,
}

impl AverageTargets {
    /// Returns the view for one ping-pong texture index.
    fn view(&self, index: usize) -> &TextureView {
        if index == 0 {
            &self.view_a
        } else {
            &self.view_b
        }
    }
}

impl ImageSpaceAverages {
    /// Returns the average texture written this frame.
    pub(crate) fn current(&self, entity: Entity) -> Option<&TextureView> {
        let entry = self.entries.get(&entity)?;

        Some(entry.view(entry.written))
    }

    /// Returns the previous frame's average texture.
    pub(crate) fn previous(&self, entity: Entity) -> Option<&TextureView> {
        let entry = self.entries.get(&entity)?;

        Some(entry.view(1 - entry.written))
    }

    /// Adds one view if needed and flips its write target for this frame.
    fn advance(&mut self, entity: Entity, device: &RenderDevice) {
        let entry = self.entries.entry(entity).or_insert_with(|| {
            let texture_a =
                device.create_texture(&bloom_descriptor(1, 1, "weather image-space average a"));
            let texture_b =
                device.create_texture(&bloom_descriptor(1, 1, "weather image-space average b"));
            let view_a = texture_a.create_view(&TextureViewDescriptor::default());
            let view_b = texture_b.create_view(&TextureViewDescriptor::default());

            AverageTargets {
                _texture_a: texture_a,
                _texture_b: texture_b,
                view_a,
                view_b,
                written: 0,
            }
        });

        entry.written = 1 - entry.written;
    }

    /// Drops averages whose camera view no longer exists.
    fn retain(&mut self, views: &[Entity]) {
        self.entries.retain(|entity, _| views.contains(entity));
    }
}

/// Width and height of one bloom or image-space render target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ImageSize {
    /// Target width in texels.
    pub(crate) width: u32,

    /// Target height in texels.
    pub(crate) height: u32,
}

impl ImageSize {
    /// Builds a target size from its named texel dimensions.
    #[must_use]
    pub(crate) const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    /// Returns the size after one 4x downsample step, clamped to at least one texel.
    #[must_use]
    pub(crate) fn downsample(width: u32, height: u32) -> Self {
        Self::new(
            (width / BLOOM_DOWNSAMPLE).max(1),
            (height / BLOOM_DOWNSAMPLE).max(1),
        )
    }
}

/// Sizes of the four bloom downsample levels in chain order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BloomLevelSizes {
    /// First and largest downsample level.
    pub(crate) first: ImageSize,

    /// Second downsample level.
    pub(crate) second: ImageSize,

    /// Third downsample level.
    pub(crate) third: ImageSize,

    /// Fourth and smallest downsample level.
    pub(crate) fourth: ImageSize,
}

impl BloomLevelSizes {
    /// Returns the four bloom downsample sizes starting from a scene size.
    #[must_use]
    pub(crate) fn for_scene(width: u32, height: u32) -> Self {
        let first = ImageSize::downsample(width, height);
        let second = ImageSize::downsample(first.width, first.height);
        let third = ImageSize::downsample(second.width, second.height);
        let fourth = ImageSize::downsample(third.width, third.height);

        Self {
            first,
            second,
            third,
            fourth,
        }
    }
}

/// Returns the Gaussian blur weight for one tap of a 13/15-tap radius.
#[cfg(test)]
#[must_use]
pub(crate) fn blur_weight(offset: f32, radius: f32) -> f32 {
    let radius = radius.max(0.0).round();
    let taps = radius as i32;
    let sigma = (radius * 0.5).max(1e-3);
    let denominator = 2.0 * sigma * sigma;
    let mut total = 0.0f32;

    for tap in -taps..=taps {
        let distance = tap as f32;

        total += (-(distance * distance) / denominator).exp();
    }

    (-(offset * offset) / denominator).exp() / total
}

/// Converts frame seconds into the retail HDR adaptation time input.
///
/// The retail HDR parameter update multiplies frame seconds by 15 and clamps
/// the result to 0..1 before the average shader raises the eye-adapt speed to
/// it. A negative value selects the retail cleared-texture path, which takes
/// the current average without easing.
#[must_use]
pub(crate) fn adaptation_time(seconds: f32) -> f32 {
    if seconds < 0.0 {
        -1.0
    } else {
        (seconds * 15.0).clamp(0.0, 1.0)
    }
}

/// Tracks whether the adapted average has been primed for the active session.
///
/// The retail adapted light survives cell changes and is cleared when a
/// session starts or ends. The first active frame takes the current average
/// without easing; later frames ease from the previous average.
#[derive(Default)]
pub(crate) struct AdaptationState {
    /// Whether an active session has already primed the adapted average.
    running: bool,
}

impl AdaptationState {
    /// Returns the frame adaptation time for one update.
    pub(crate) fn frame_seconds(&mut self, active: bool, delta_seconds: f32) -> f32 {
        if !active {
            self.running = false;

            return -1.0;
        }

        if self.running {
            adaptation_time(delta_seconds)
        } else {
            self.running = true;

            -1.0
        }
    }
}

/// Returns the eye-adaptation blend factor for one frame.
///
/// A negative duration starts over from the current average, zero keeps the
/// previous average and positive durations ease by `1 - speed^seconds`.
#[cfg(test)]
#[must_use]
pub(crate) fn adaptation_step(speed: f32, seconds: f32) -> f32 {
    if seconds < 0.0 {
        1.0
    } else if seconds == 0.0 {
        0.0
    } else {
        1.0 - speed.max(0.0).powf(seconds)
    }
}

/// Averages four corner samples, eases toward the previous average and clamps
/// the result's length to the upper luminance limit.
#[cfg(test)]
#[must_use]
pub(crate) fn adapted_average(
    corners: [[f32; 3]; 4],
    previous: [f32; 3],
    speed: f32,
    seconds: f32,
    upper_clamp: f32,
) -> [f32; 3] {
    let mut average = [0.0f32; 3];

    for corner in corners {
        for (channel, value) in corner.into_iter().enumerate() {
            average[channel] += value * 0.25;
        }
    }

    if seconds >= 0.0 {
        let step = adaptation_step(speed, seconds);

        for (channel, value) in average.iter_mut().enumerate() {
            *value = step * *value + (1.0 - step) * previous[channel];
        }
    }

    let length = (average[0] * average[0] + average[1] * average[1] + average[2] * average[2])
        .sqrt()
        .max(MIN_LUMINANCE_LENGTH);
    let scale = length.min(upper_clamp) / length;

    average.map(|channel| channel * scale)
}

/// Creates one bloom intermediate texture descriptor.
fn bloom_descriptor(width: u32, height: u32, label: &'static str) -> TextureDescriptor<'static> {
    TextureDescriptor {
        label: Some(label),
        size: Extent3d {
            width: width.max(1),
            height: height.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: BLOOM_FORMAT,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    }
}

/// Allocates the downsample and blur textures for one scene size.
fn create_targets(
    cache: &mut TextureCache,
    device: &RenderDevice,
    width: u32,
    height: u32,
) -> ImageSpaceTargets {
    let sizes = BloomLevelSizes::for_scene(width, height);
    let mut create_level = |size: ImageSize| {
        cache.get(
            device,
            bloom_descriptor(size.width, size.height, "weather image-space downsample"),
        )
    };
    let first_level = create_level(sizes.first);
    let second_level = create_level(sizes.second);
    let third_level = create_level(sizes.third);
    let fourth_level = create_level(sizes.fourth);
    let vertical = cache.get(
        device,
        bloom_descriptor(
            sizes.first.width,
            sizes.first.height,
            "weather image-space bloom vertical",
        ),
    );
    let horizontal = cache.get(
        device,
        bloom_descriptor(
            sizes.first.width,
            sizes.first.height,
            "weather image-space bloom horizontal",
        ),
    );

    ImageSpaceTargets {
        first_level,
        second_level,
        third_level,
        fourth_level,
        vertical,
        horizontal,
    }
}

/// Per-view components read while preparing bloom intermediate textures.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct ImageSpaceTargetView {
    /// View entity whose targets are prepared.
    entity: Entity,

    /// Main view target supplying the bloom chain base dimensions.
    view_target: &'static ViewTarget,

    /// Existing bloom targets replaced when already prepared.
    existing: Option<&'static mut ImageSpaceTargets>,
}

/// Prepares bloom intermediate textures and advances each view's average pair.
pub(crate) fn prepare_image_space_targets(
    mut commands: Commands,
    mut cache: ResMut<TextureCache>,
    mut averages: ResMut<ImageSpaceAverages>,
    device: Res<RenderDevice>,
    mut views: Query<ImageSpaceTargetView>,
) {
    let mut seen = Vec::new();

    for mut view in &mut views {
        let entity = view.entity;
        seen.push(entity);
        averages.advance(entity, &device);

        let size = view.view_target.main_texture().size();
        let targets = create_targets(&mut cache, &device, size.width, size.height);

        if let Some(existing) = view.existing.as_mut() {
            **existing = targets;
        } else {
            commands.entity(entity).insert(targets);
        }
    }

    averages.retain(&seen);
}

/// Returns the default sampler descriptor for the post-process chain.
#[must_use]
pub(crate) fn bloom_sampler() -> SamplerDescriptor<'static> {
    SamplerDescriptor {
        mag_filter: FilterMode::Linear,
        min_filter: FilterMode::Linear,
        ..default()
    }
}
