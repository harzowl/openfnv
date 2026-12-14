//! Per-time-slot weather image-space tint and fade.

use openfnv_data::Weather;
use openfnv_world::World;

use crate::sun::Timing;

/// Accumulated screen tint and fade for one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ImageSpaceLook {
    /// Tint colour in RGBA: RGB scales the image and alpha is its strength.
    pub tint: [f32; 4],

    /// Fade colour in RGBA: RGB replaces the image and alpha is its strength.
    pub fade: [f32; 4],
}

impl Default for ImageSpaceLook {
    fn default() -> Self {
        Self {
            tint: [1.0, 1.0, 1.0, 0.0],
            fade: [1.0, 1.0, 1.0, 0.0],
        }
    }
}

impl ImageSpaceLook {
    /// Evaluates the weighted current and previous weather modifiers.
    #[must_use]
    pub(crate) fn resolve(
        world: &World,
        weather: &Weather,
        previous: Option<&Weather>,
        percent: f32,
        first: usize,
        second: usize,
        weight: f32,
    ) -> Self {
        let mut tint = [0.0f32; 4];
        let mut fade = [0.0f32; 4];

        let mut add = |weather: &Weather, slot: usize, strength: f32| {
            if strength <= 0.0 {
                return;
            }

            let Some(form) = weather.image_space_modifiers.get(slot).copied().flatten() else {
                return;
            };
            let Some(form) = world.form(form) else {
                return;
            };
            let Some(modifier) = world.image_space_modifier_data(form) else {
                return;
            };
            let tint_color = modifier.tint_at(0.0);
            let fade_color = modifier.fade_at(0.0);

            let tint_strength = strength * tint_color[3];
            let fade_strength = strength * fade_color[3];

            for channel in 0..3 {
                tint[channel] += tint_color[channel] * tint_strength;
                fade[channel] += fade_color[channel] * fade_strength;
            }

            tint[3] += tint_strength;
            fade[3] += fade_strength;
        };

        for (slot, slot_weight) in [(first, weight), (second, 1.0 - weight)] {
            add(weather, slot, slot_weight * percent);

            if let Some(previous) = previous {
                add(previous, slot, slot_weight * (1.0 - percent));
            }
        }

        Self {
            tint: finish(tint),
            fade: finish(fade),
        }
    }
}

/// Normalizes alpha-weighted sums back to straight colour and clamps alpha.
fn finish(mut color: [f32; 4]) -> [f32; 4] {
    let alpha = color[3];

    if alpha <= f32::EPSILON {
        return [1.0, 1.0, 1.0, 0.0];
    }

    color[0] /= alpha;
    color[1] /= alpha;
    color[2] /= alpha;
    color[3] = alpha.clamp(0.0, 1.0);
    color
}

/// Convenience wrapper using an already resolved timing blend.
pub(crate) fn resolve_for(
    world: &World,
    weather: &Weather,
    previous: Option<&Weather>,
    percent: f32,
    hour: f32,
    timing: Timing,
    extension: f32,
) -> ImageSpaceLook {
    let (first, second, weight) = timing.blend_with_extension(hour, extension);

    ImageSpaceLook::resolve(world, weather, previous, percent, first, second, weight)
}

#[cfg(test)]
mod tests {
    use super::*;
    use openfnv_data::{ImageSpaceColorKey, ImageSpaceModifier, RecordKind, Weather};
    use openfnv_world::World;

    fn key(time: f32, color: [f32; 4]) -> ImageSpaceColorKey {
        ImageSpaceColorKey { time, color }
    }

    fn transition_world() -> (World, Weather, Weather) {
        let mut world = World::new();
        let tint_form = world
            .add_form(
                openfnv_core::FormId::from_raw(0x810),
                RecordKind::ImageSpaceModifier,
                0,
            )
            .expect("tint form");
        let fade_form = world
            .add_form(
                openfnv_core::FormId::from_raw(0x811),
                RecordKind::ImageSpaceModifier,
                0,
            )
            .expect("fade form");
        let tint = ImageSpaceModifier {
            tint_keys: vec![key(0.0, [0.5, 0.25, 0.75, 0.5])],
            ..ImageSpaceModifier::default()
        };
        let fade = ImageSpaceModifier {
            fade_keys: vec![key(0.0, [0.1, 0.2, 0.3, 0.4])],
            ..ImageSpaceModifier::default()
        };

        world
            .set_image_space_modifier(tint_form, tint)
            .expect("tint");
        world
            .set_image_space_modifier(fade_form, fade)
            .expect("fade");

        let current = Weather {
            image_space_modifiers: [
                None,
                Some(openfnv_core::FormId::from_raw(0x810)),
                None,
                None,
                None,
                None,
            ],
            ..Weather::default()
        };
        let previous = Weather {
            image_space_modifiers: [
                None,
                Some(openfnv_core::FormId::from_raw(0x811)),
                None,
                None,
                None,
                None,
            ],
            ..Weather::default()
        };

        (world, current, previous)
    }

    #[test]
    fn image_space_blends_slots_and_weather_transition() {
        let (world, current, previous) = transition_world();
        let look = ImageSpaceLook::resolve(&world, &current, Some(&previous), 0.5, 1, 3, 1.0);

        assert!((look.tint[3] - 0.25).abs() < 1e-6);
        assert!((look.tint[0] - 0.5).abs() < 1e-6);
        assert!((look.tint[1] - 0.25).abs() < 1e-6);
        assert!((look.fade[3] - 0.2).abs() < 1e-6);
        assert!((look.fade[2] - 0.3).abs() < 1e-6);
    }
}
