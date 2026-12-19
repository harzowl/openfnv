//! Base and per-time-slot weather image-space parameters.

pub(crate) mod bloom;
pub(crate) mod pass;
pub(crate) mod post;
mod slots;

use openfnv_core::{Rgba, Seconds};
use openfnv_data::{
    ImageSpaceColumn, ImageSpaceModifier, ImageSpaceParameterData, Weather, WeatherSlot,
};
use openfnv_world::{CellHandle, World};

use crate::sky::celestial::sun::Timing;
use slots::slot_blend;

/// Luminance ramp bounds for the resolved image-space look.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct LuminanceRamp {
    /// Lower luminance ramp bound.
    pub min: f32,

    /// Upper luminance ramp bound.
    pub max: f32,
}

impl LuminanceRamp {
    /// Builds ramp bounds from their named limits.
    #[must_use]
    pub(crate) const fn new(min: f32, max: f32) -> Self {
        Self { min, max }
    }
}

/// Resolved screen grade for one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ImageSpaceLook {
    /// Saturation multiplier applied during grading.
    ///
    /// One leaves decoded saturation unchanged; weather modifiers combine
    /// multiplicatively before this value is used.
    pub saturation: f32,

    /// Contrast pivot in display-space luminance.
    pub contrast_pivot: f32,

    /// Contrast multiplier applied around `contrast_pivot`.
    ///
    /// One leaves contrast unchanged after weather modifiers are accumulated.
    pub contrast: f32,

    /// Brightness multiplier applied after contrast.
    ///
    /// One leaves brightness unchanged after weather modifiers are accumulated.
    pub brightness: f32,

    /// Eye adaptation speed exponent used by the bloom luminance average.
    pub eye_adapt_speed: f32,

    /// Bloom bright-pass blur radius in texels.
    pub blur_radius: f32,

    /// Multiplier on lit self-lit surfaces.
    pub emissive_multiplier: f32,

    /// Target luminance limit used by the final HDR combine.
    pub target_luminance: f32,

    /// Tint colour in RGBA: RGB is the display-space tint and alpha its strength.
    pub tint: Rgba,

    /// Fade colour in RGBA: RGB replaces the image and alpha its strength.
    pub fade: Rgba,

    /// Upper clamp on the adapted average luminance.
    pub upper_luminance_clamp: f32,

    /// Bright-pass source scale.
    pub bright_scale: f32,

    /// Bright-pass source clamp.
    pub bright_clamp: f32,

    /// Effective sky-shader brightness after weather modifiers.
    pub sky_brightness: f32,

    /// Luminance ramp bounds.
    pub luminance_ramp: LuminanceRamp,

    /// Sunlight multiplier used by outdoor lit shaders.
    pub sunlight_dimmer: f32,

    /// Grass multiplier used by outdoor grass shaders.
    pub grass_dimmer: f32,

    /// Tree multiplier used by outdoor foliage shaders.
    pub tree_dimmer: f32,

    /// Shader enable bits from the base `IMGS` parameters.
    pub shader_constants: u32,
}

impl Default for ImageSpaceLook {
    fn default() -> Self {
        Self {
            saturation: 1.0,
            contrast_pivot: 0.5,
            contrast: 1.0,
            brightness: 1.0,
            eye_adapt_speed: 0.5,
            blur_radius: 7.0,
            emissive_multiplier: 1.0,
            target_luminance: 1.0,
            upper_luminance_clamp: 1.0,
            bright_scale: 2.25,
            bright_clamp: 0.225,
            sky_brightness: 1.0,
            luminance_ramp: LuminanceRamp::new(0.0, 0.0),
            sunlight_dimmer: 1.5,
            grass_dimmer: 1.5,
            tree_dimmer: 1.0,
            tint: Rgba::new(1.0, 1.0, 1.0, 0.0),
            fade: Rgba::new(1.0, 1.0, 1.0, 0.0),
            shader_constants: 0,
        }
    }
}

/// Hour, climate boundaries and extension used to select weather slots.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ImageSpaceTime {
    /// Current game hour.
    pub hour: f32,

    /// Climate sunrise and sunset boundaries in hours.
    pub timing: Timing,

    /// Daytime colour extension in hours.
    pub extension: f32,
}

/// Weather parameter accumulation before it is combined with the base.
struct WeatherAccumulator {
    /// Multiplier-column contributions mapped into the parameter blocks.
    multiply: ImageSpaceParameterData,

    /// Additive-column contributions mapped into the parameter blocks.
    add: ImageSpaceParameterData,

    /// Alpha-scaled straight weather tint accumulated from all slots.
    tint: Rgba,

    /// Alpha-scaled straight weather fade accumulated from all slots.
    fade: Rgba,
}

impl WeatherAccumulator {
    /// Creates an empty accumulator before any weather slot is evaluated.
    fn new() -> Self {
        Self {
            multiply: ImageSpaceParameterData::default(),
            add: ImageSpaceParameterData::default(),
            tint: Rgba::default(),
            fade: Rgba::default(),
        }
    }

    /// Adds one weather slot's modifier evaluation at its strength.
    fn add_slot(&mut self, world: &World, weather: &Weather, slot: WeatherSlot, strength: f32) {
        if strength <= 0.0 {
            return;
        }

        let modifier = weather
            .image_space_modifiers
            .get(slot)
            .and_then(|id| world.form(id))
            .and_then(|form| world.image_space_modifier_data(form));

        if let Some(modifier) = modifier {
            self.add_modifier(modifier, strength);
        } else {
            self.add_default(strength);
        }
    }

    /// Adds one decoded modifier's tracks, tint and fade at `strength`.
    fn add_modifier(&mut self, modifier: &ImageSpaceModifier, strength: f32) {
        for row in 0..21 {
            let multiply =
                modifier.row_at(row, ImageSpaceColumn::Multiply, Seconds::new(0.0)) * strength;
            let add = modifier.row_at(row, ImageSpaceColumn::Add, Seconds::new(0.0)) * strength;
            self.multiply.add_row(row, multiply);
            self.add.add_row(row, add);
        }

        let tint = modifier.tint_at(Seconds::new(0.0));
        self.tint.red += tint.red * strength;
        self.tint.green += tint.green * strength;
        self.tint.blue += tint.blue * strength;
        self.tint.alpha += tint.alpha * strength;

        let fade = modifier.fade_at(Seconds::new(0.0));
        self.fade.red += fade.red * strength;
        self.fade.green += fade.green * strength;
        self.fade.blue += fade.blue * strength;
        self.fade.alpha += fade.alpha * strength;
    }

    /// Adds the neutral modifier used when a weather slot names no form.
    fn add_default(&mut self, strength: f32) {
        self.multiply.add_default_multiplier(strength);
    }
}

impl ImageSpaceLook {
    /// Returns the base image-space look for a cell without weather changes.
    #[must_use]
    pub(crate) fn for_cell_base(world: &World, cell: CellHandle) -> Self {
        let Some(space) = world.usable_image_space(cell) else {
            return Self::default();
        };

        let parameters = space.parameters;
        let tint = combine_tint(&parameters, Rgba::default());

        Self::from_parameters(parameters, tint, Rgba::new(1.0, 1.0, 1.0, 0.0))
    }

    /// Resolves base and weather image-space parameters for one frame.
    #[must_use]
    pub(crate) fn resolve(
        world: &World,
        cell: CellHandle,
        weather: &Weather,
        previous: Option<&Weather>,
        percent: f32,
        time: ImageSpaceTime,
    ) -> Self {
        let Some(base) = world.usable_image_space(cell).map(|space| space.parameters) else {
            return Self::default();
        };

        let blend = slot_blend(time.hour, time.timing, time.extension);
        let current = if previous.is_some() {
            percent.clamp(0.0, 1.0)
        } else {
            1.0
        };
        let mut accumulator = WeatherAccumulator::new();

        accumulator.add_slot(world, weather, blend.first, current * blend.weight);

        if let Some(second) = blend.second {
            accumulator.add_slot(world, weather, second, current * (1.0 - blend.weight));
        }

        if let Some(previous) = previous {
            let previous_share = 1.0 - current;
            accumulator.add_slot(world, previous, blend.first, previous_share * blend.weight);

            if let Some(second) = blend.second {
                accumulator.add_slot(
                    world,
                    previous,
                    second,
                    previous_share * (1.0 - blend.weight),
                );
            }
        }

        let mut parameters = base;
        parameters.combine_weather(&accumulator.add, &accumulator.multiply);

        let tint = combine_tint(&base, accumulator.tint);
        let fade = combine_fade(accumulator.fade);

        Self::from_parameters(parameters, tint, fade)
    }

    /// Builds a look from final parameters and normalized tint/fade colours.
    fn from_parameters(parameters: ImageSpaceParameterData, tint: Rgba, fade: Rgba) -> Self {
        let first = parameters.first;
        let grade = parameters.color_and_alpha;

        Self {
            saturation: grade.saturation,
            contrast_pivot: grade.contrast_pivot,
            contrast: grade.contrast,
            brightness: grade.brightness,
            eye_adapt_speed: first.eye_adapt_speed,
            blur_radius: first.blur_radius,
            emissive_multiplier: first.emissive_multiplier,
            target_luminance: first.target_luminance,
            upper_luminance_clamp: first.upper_luminance_clamp,
            bright_scale: first.bright_scale,
            bright_clamp: first.bright_clamp,
            sky_brightness: first.sky_brightness,
            luminance_ramp: LuminanceRamp::new(first.luminance_ramp_min, first.luminance_ramp_max),
            sunlight_dimmer: first.sunlight_dimmer,
            grass_dimmer: first.grass_dimmer,
            tree_dimmer: first.tree_dimmer,
            tint,
            fade,
            shader_constants: parameters.shader_constants,
        }
    }
}

/// Combines the base tint with the accumulated weather tint.
///
/// The base tint is premultiplied by its alpha at the start of the retail
/// modifier pass. The weather tint is premultiplied by its accumulated alpha
/// and added; the result is divided by the total alpha and uses the larger
/// tint strength.
fn combine_tint(base: &ImageSpaceParameterData, weather: Rgba) -> Rgba {
    let grade = base.color_and_alpha;
    let base_alpha = grade.tint_alpha;
    let weather_alpha = weather.alpha;
    let total_alpha = base_alpha + weather_alpha;

    if total_alpha <= f32::EPSILON {
        return Rgba::new(1.0, 1.0, 1.0, base_alpha.max(weather_alpha));
    }

    let channel = |base_channel: f32, weather_channel: f32| {
        (base_channel * base_alpha + weather_channel * weather_alpha) / total_alpha
    };

    Rgba::new(
        channel(grade.tint_red, weather.red),
        channel(grade.tint_green, weather.green),
        channel(grade.tint_blue, weather.blue),
        base_alpha.max(weather_alpha),
    )
}

/// Combines accumulated weather fade colours.
fn combine_fade(weather: Rgba) -> Rgba {
    let alpha = weather.alpha;

    if alpha <= f32::EPSILON {
        return Rgba::new(1.0, 1.0, 1.0, 0.0);
    }

    // The retail pass premultiplies the accumulated fade by alpha and then
    // divides by the same alpha; keep the straight colour and alpha.
    Rgba::new(
        weather.red * alpha / alpha,
        weather.green * alpha / alpha,
        weather.blue * alpha / alpha,
        alpha,
    )
}
