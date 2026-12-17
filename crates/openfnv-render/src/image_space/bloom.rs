//! Bloom chain targets, average luminance textures and scheduling helpers.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy::render::render_resource::{
    Extent3d, FilterMode, SamplerDescriptor, Texture, TextureDescriptor, TextureDimension,
    TextureFormat, TextureUsages, TextureView, TextureViewDescriptor,
};
use bevy::render::renderer::RenderDevice;
use bevy::render::texture::{CachedTexture, TextureCache};
use bevy::render::view::ViewTarget;

/// Number of 4x downsample levels before the average is taken.
pub(crate) const BLOOM_LEVELS: usize = 4;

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
    /// Keeps both textures alive.
    _textures: [Texture; 2],

    /// Views of the texture pair.
    views: [TextureView; 2],

    /// Index of the texture written this frame.
    written: usize,
}

impl ImageSpaceAverages {
    /// Returns the average texture written this frame.
    pub(crate) fn current(&self, entity: Entity) -> Option<&TextureView> {
        let entry = self.entries.get(&entity)?;

        entry.views.get(entry.written)
    }

    /// Returns the previous frame's average texture.
    pub(crate) fn previous(&self, entity: Entity) -> Option<&TextureView> {
        let entry = self.entries.get(&entity)?;

        entry.views.get(1 - entry.written)
    }

    /// Adds one view if needed and flips its write target for this frame.
    fn advance(&mut self, entity: Entity, device: &RenderDevice) {
        let entry = self.entries.entry(entity).or_insert_with(|| {
            let textures = [0, 1].map(|index| {
                let label = if index == 0 {
                    "weather image-space average a"
                } else {
                    "weather image-space average b"
                };

                device.create_texture(&bloom_descriptor(1, 1, label))
            });
            let views =
                [0, 1].map(|index| textures[index].create_view(&TextureViewDescriptor::default()));

            AverageTargets {
                _textures: textures,
                views,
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

/// Returns the size after one 4x downsample step, clamped to at least one texel.
#[must_use]
pub(crate) fn downsample_size(width: u32, height: u32) -> (u32, u32) {
    (
        (width / BLOOM_DOWNSAMPLE).max(1),
        (height / BLOOM_DOWNSAMPLE).max(1),
    )
}

/// Returns the four bloom downsample sizes starting from a scene size.
#[must_use]
pub(crate) fn bloom_level_sizes(width: u32, height: u32) -> [(u32, u32); BLOOM_LEVELS] {
    let mut size = (width, height);

    std::array::from_fn(|_| {
        size = downsample_size(size.0, size.1);

        size
    })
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
    let sizes = bloom_level_sizes(width, height);
    let mut create_level = |index: usize| {
        let (level_width, level_height) = sizes[index];

        cache.get(
            device,
            bloom_descriptor(level_width, level_height, "weather image-space downsample"),
        )
    };
    let first_level = create_level(0);
    let second_level = create_level(1);
    let third_level = create_level(2);
    let fourth_level = create_level(3);
    let (blur_width, blur_height) = sizes[0];
    let vertical = cache.get(
        device,
        bloom_descriptor(
            blur_width,
            blur_height,
            "weather image-space bloom vertical",
        ),
    );
    let horizontal = cache.get(
        device,
        bloom_descriptor(
            blur_width,
            blur_height,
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

/// Prepares bloom intermediate textures and advances each view's average pair.
pub(crate) fn prepare_image_space_targets(
    mut commands: Commands,
    mut cache: ResMut<TextureCache>,
    mut averages: ResMut<ImageSpaceAverages>,
    device: Res<RenderDevice>,
    mut views: Query<(Entity, &ViewTarget, Option<&mut ImageSpaceTargets>)>,
) {
    let mut seen = Vec::new();

    for (entity, view_target, existing) in &mut views {
        seen.push(entity);
        averages.advance(entity, &device);

        let size = view_target.main_texture().size();
        let targets = create_targets(&mut cache, &device, size.width, size.height);

        if let Some(mut existing) = existing {
            *existing = targets;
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
