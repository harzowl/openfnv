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
use slots::SlotBlend;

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

/// Color grade inputs for the final image-space combine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ImageSpaceGrade {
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
}

/// Bloom and emissive response inputs for the image-space pass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ImageSpaceBloom {
    /// Bright-pass source scale.
    pub bright_scale: f32,

    /// Bright-pass source clamp.
    pub bright_clamp: f32,

    /// Bloom bright-pass blur radius in texels.
    pub blur_radius: f32,

    /// Multiplier on lit self-lit surfaces.
    pub emissive_multiplier: f32,
}

/// Eye adaptation and HDR luminance limits for the final combine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ImageSpaceExposure {
    /// Eye adaptation speed exponent used by the bloom luminance average.
    pub eye_adapt_speed: f32,

    /// Target luminance limit used by the final HDR combine.
    pub target_luminance: f32,

    /// Upper clamp on the adapted average luminance.
    pub upper_luminance_clamp: f32,
}

/// Sky brightness and outdoor shader dimmers derived from weather modifiers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ImageSpaceLighting {
    /// Effective sky-shader brightness after weather modifiers.
    pub sky_brightness: f32,

    /// Sunlight multiplier used by outdoor lit shaders.
    pub sunlight_dimmer: f32,

    /// Grass multiplier used by outdoor grass shaders.
    pub grass_dimmer: f32,

    /// Tree multiplier used by outdoor foliage shaders.
    pub tree_dimmer: f32,

    /// Shader enable bits from the base `IMGS` parameters.
    pub shader_constants: u32,
}

/// Tint, fade and luminance ramp colours for the final combine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ImageSpaceColor {
    /// Tint colour in RGBA: RGB is the display-space tint and alpha its strength.
    pub tint: Rgba,

    /// Fade colour in RGBA: RGB replaces the image and alpha its strength.
    pub fade: Rgba,

    /// Luminance ramp bounds.
    pub luminance_ramp: LuminanceRamp,
}

impl Default for ImageSpaceGrade {
    fn default() -> Self {
        Self {
            saturation: 1.0,
            contrast_pivot: 0.5,
            contrast: 1.0,
            brightness: 1.0,
        }
    }
}

impl Default for ImageSpaceBloom {
    fn default() -> Self {
        Self {
            bright_scale: 2.25,
            bright_clamp: 0.225,
            blur_radius: 7.0,
            emissive_multiplier: 1.0,
        }
    }
}

impl Default for ImageSpaceExposure {
    fn default() -> Self {
        Self {
            eye_adapt_speed: 0.5,
            target_luminance: 1.0,
            upper_luminance_clamp: 1.0,
        }
    }
}

impl Default for ImageSpaceLighting {
    fn default() -> Self {
        Self {
            sky_brightness: 1.0,
            sunlight_dimmer: 1.5,
            grass_dimmer: 1.5,
            tree_dimmer: 1.0,
            shader_constants: 0,
        }
    }
}

impl Default for ImageSpaceColor {
    fn default() -> Self {
        Self {
            tint: Rgba::transparent_white(),
            fade: Rgba::transparent_white(),
            luminance_ramp: LuminanceRamp::new(0.0, 0.0),
        }
    }
}

/// Resolved screen grade for one frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct ImageSpaceLook {
    /// Color grade inputs.
    pub grade: ImageSpaceGrade,

    /// Bloom and emissive response inputs.
    pub bloom: ImageSpaceBloom,

    /// Eye adaptation and HDR luminance limits.
    pub exposure: ImageSpaceExposure,

    /// Sky brightness and outdoor shader dimmers.
    pub lighting: ImageSpaceLighting,

    /// Tint, fade and luminance ramp composition.
    pub color: ImageSpaceColor,
}

/// Hour and daytime extension used to select weather slots.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SlotWindow {
    /// Current game hour.
    pub hour: f32,

    /// Daytime colour extension in hours.
    pub extension: f32,
}

impl SlotWindow {
    /// Builds the game hour and daytime colour extension.
    #[must_use]
    pub(crate) const fn new(hour: f32, extension: f32) -> Self {
        Self { hour, extension }
    }
}

/// Hour, climate boundaries and extension used to select weather slots.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ImageSpaceTime {
    /// Climate sunrise and sunset boundaries in hours.
    pub timing: Timing,

    /// Current hour and daytime colour extension.
    pub window: SlotWindow,
}

impl ImageSpaceTime {
    /// Selects the image-space slot pair and first-slot share.
    fn blend(self) -> SlotBlend {
        SlotBlend::select(self.window.hour, self.timing, self.window.extension)
    }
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

        Self::from_parameters(parameters, tint, Rgba::transparent_white())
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

        let blend = time.blend();
        let current = if previous.is_some() {
            percent.clamp(0.0, 1.0)
        } else {
            1.0
        };
        let mut accumulator = WeatherAccumulator::new();

        let weight = blend.weight.value();

        accumulator.add_slot(world, weather, blend.first, current * weight);

        if let Some(second) = blend.second {
            accumulator.add_slot(world, weather, second, current * blend.weight.inverse());
        }

        if let Some(previous) = previous {
            let previous_share = 1.0 - current;
            accumulator.add_slot(world, previous, blend.first, previous_share * weight);

            if let Some(second) = blend.second {
                accumulator.add_slot(
                    world,
                    previous,
                    second,
                    previous_share * blend.weight.inverse(),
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
            grade: ImageSpaceGrade {
                saturation: grade.saturation,
                contrast_pivot: grade.contrast_pivot,
                contrast: grade.contrast,
                brightness: grade.brightness,
            },
            bloom: ImageSpaceBloom {
                bright_scale: first.bright_scale,
                bright_clamp: first.bright_clamp,
                blur_radius: first.blur_radius,
                emissive_multiplier: first.emissive_multiplier,
            },
            exposure: ImageSpaceExposure {
                eye_adapt_speed: first.eye_adapt_speed,
                target_luminance: first.target_luminance,
                upper_luminance_clamp: first.upper_luminance_clamp,
            },
            lighting: ImageSpaceLighting {
                sky_brightness: first.sky_brightness,
                sunlight_dimmer: first.sunlight_dimmer,
                grass_dimmer: first.grass_dimmer,
                tree_dimmer: first.tree_dimmer,
                shader_constants: parameters.shader_constants,
            },
            color: ImageSpaceColor {
                tint,
                fade,
                luminance_ramp: LuminanceRamp::new(
                    first.luminance_ramp_min,
                    first.luminance_ramp_max,
                ),
            },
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
        return Rgba::white_with_alpha(base_alpha.max(weather_alpha));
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
        return Rgba::transparent_white();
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
