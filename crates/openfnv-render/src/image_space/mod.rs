//! Base and per-time-slot weather image-space parameters.

pub(crate) mod bloom;
pub(crate) mod pass;
pub(crate) mod post;

use openfnv_data::{ImageSpaceModifier, ImageSpaceParameterData, Weather};
use openfnv_world::{CellHandle, World};

use crate::sky::color::{DAY, HIGH_NOON, LAST_HOUR, NIGHT, NOON, SUNRISE, SUNSET};
use crate::sky::sun::Timing;

/// Resolved screen grade for one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ImageSpaceLook {
    /// Saturation multiplier.
    pub saturation: f32,

    /// Contrast pivot in display-space luminance.
    pub contrast_pivot: f32,

    /// Contrast multiplier.
    pub contrast: f32,

    /// Brightness multiplier.
    pub brightness: f32,

    /// Eye adaptation speed exponent used by the bloom luminance average.
    pub eye_adapt_speed: f32,

    /// Bloom bright-pass blur radius in texels.
    pub blur_radius: f32,

    /// Multiplier on lit self-lit surfaces.
    pub emissive_multiplier: f32,

    /// Target luminance limit used by the final HDR combine.
    pub target_luminance: f32,

    /// Upper clamp on the adapted average luminance.
    pub upper_luminance_clamp: f32,

    /// Bright-pass source scale.
    pub bright_scale: f32,

    /// Bright-pass source clamp.
    pub bright_clamp: f32,

    /// Effective sky-shader brightness after weather modifiers.
    pub sky_brightness: f32,

    /// Lower luminance ramp bound.
    pub luminance_ramp_min: f32,

    /// Upper luminance ramp bound.
    pub luminance_ramp_max: f32,

    /// Sunlight multiplier used by outdoor lit shaders.
    pub sunlight_dimmer: f32,

    /// Grass multiplier used by outdoor grass shaders.
    pub grass_dimmer: f32,

    /// Tree multiplier used by outdoor foliage shaders.
    pub tree_dimmer: f32,

    /// Tint colour in RGBA: RGB is the display-space tint and alpha its strength.
    pub tint: [f32; 4],

    /// Fade colour in RGBA: RGB replaces the image and alpha its strength.
    pub fade: [f32; 4],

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
            luminance_ramp_min: 0.0,
            luminance_ramp_max: 0.0,
            sunlight_dimmer: 1.5,
            grass_dimmer: 1.5,
            tree_dimmer: 1.0,
            tint: [1.0, 1.0, 1.0, 0.0],
            fade: [1.0, 1.0, 1.0, 0.0],
            shader_constants: 0,
        }
    }
}

/// Selected image-space slots and the first slot's share.
#[derive(Debug, Clone, Copy, PartialEq)]
struct SlotBlend {
    /// Slot receiving `weight` of the blended strength.
    first: usize,

    /// Adjacent slot receiving the remaining strength, when blending.
    second: Option<usize>,

    /// Share of the strength assigned to the first slot.
    weight: f32,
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
    tint: [f32; 4],

    /// Alpha-scaled straight weather fade accumulated from all slots.
    fade: [f32; 4],
}

impl WeatherAccumulator {
    /// Creates an empty accumulator before any weather slot is evaluated.
    fn new() -> Self {
        Self {
            multiply: ImageSpaceParameterData::default(),
            add: ImageSpaceParameterData::default(),
            tint: [0.0; 4],
            fade: [0.0; 4],
        }
    }

    /// Adds one weather slot's modifier evaluation at its strength.
    fn add_slot(&mut self, world: &World, weather: &Weather, slot: usize, strength: f32) {
        if strength <= 0.0 {
            return;
        }

        let modifier = weather
            .image_space_modifiers
            .get(slot)
            .copied()
            .flatten()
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
            for column in 0..2 {
                let value = modifier.row_at(row, column, 0.0) * strength;
                self.add_row(row, column, value);
            }
        }

        for (index, value) in modifier.tint_at(0.0).into_iter().enumerate() {
            self.tint[index] += value * strength;
        }

        for (index, value) in modifier.fade_at(0.0).into_iter().enumerate() {
            self.fade[index] += value * strength;
        }
    }

    /// Adds the neutral modifier used when a weather slot names no form.
    fn add_default(&mut self, strength: f32) {
        for value in self.multiply.first.iter_mut().take(14) {
            *value += strength;
        }

        for value in &mut self.multiply.second {
            *value += strength;
        }

        for value in self.multiply.color_and_alpha.iter_mut().take(4) {
            *value += strength;
        }
    }

    /// Stores one row/column contribution in the weather parameter blocks.
    fn add_row(&mut self, row: usize, column: usize, value: f32) {
        let target = if column == 0 {
            &mut self.multiply
        } else {
            &mut self.add
        };

        match row {
            0..=13 => target.first[row] += value,
            14..=16 => target.second[row - 14] += value,
            17..=20 => target.color_and_alpha[row - 17] += value,
            _ => {}
        }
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
        let tint = combine_tint(&parameters, &[0.0; 4]);

        Self::from_parameters(parameters, tint, [1.0, 1.0, 1.0, 0.0])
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
        combine_weather(&mut parameters, &accumulator);

        let tint = combine_tint(&base, &accumulator.tint);
        let fade = combine_fade(&accumulator.fade);

        Self::from_parameters(parameters, tint, fade)
    }

    /// Builds a look from final parameters and normalized tint/fade colours.
    fn from_parameters(
        parameters: ImageSpaceParameterData,
        tint: [f32; 4],
        fade: [f32; 4],
    ) -> Self {
        let first = parameters.first;

        Self {
            saturation: parameters.color_and_alpha[0],
            contrast_pivot: parameters.color_and_alpha[1],
            contrast: parameters.color_and_alpha[2],
            brightness: parameters.color_and_alpha[3],
            eye_adapt_speed: first[0],
            blur_radius: first[1],
            emissive_multiplier: first[3],
            target_luminance: first[4],
            upper_luminance_clamp: first[5],
            bright_scale: first[6],
            bright_clamp: first[7],
            sky_brightness: first[8],
            luminance_ramp_min: first[9],
            luminance_ramp_max: first[10],
            sunlight_dimmer: first[11],
            grass_dimmer: first[12],
            tree_dimmer: first[13],
            tint,
            fade,
            shader_constants: parameters.shader_constants,
        }
    }
}

/// Combines the weather multiplier and adder blocks into `current`.
fn combine_weather(current: &mut ImageSpaceParameterData, weather: &WeatherAccumulator) {
    for index in 0..15 {
        current.first[index] =
            weather.add.first[index] + weather.multiply.first[index] * current.first[index];
    }

    for index in 0..3 {
        current.second[index] =
            weather.add.second[index] + weather.multiply.second[index] * current.second[index];
    }

    for index in 0..12 {
        current.color_and_alpha[index] = weather.add.color_and_alpha[index]
            + weather.multiply.color_and_alpha[index] * current.color_and_alpha[index];
    }
}

/// Combines the base tint with the accumulated weather tint.
///
/// The base tint is premultiplied by its alpha at the start of the retail
/// modifier pass. The weather tint is premultiplied by its accumulated alpha
/// and added; the result is divided by the total alpha and uses the larger
/// tint strength.
fn combine_tint(base: &ImageSpaceParameterData, weather: &[f32; 4]) -> [f32; 4] {
    let base_alpha = base.color_and_alpha[7];
    let weather_alpha = weather[3];
    let total_alpha = base_alpha + weather_alpha;

    if total_alpha <= f32::EPSILON {
        return [1.0, 1.0, 1.0, base_alpha.max(weather_alpha)];
    }

    let mut color = [0.0f32; 4];

    for channel in 0..3 {
        color[channel] = (base.color_and_alpha[4 + channel] * base_alpha
            + weather[channel] * weather_alpha)
            / total_alpha;
    }

    color[3] = base_alpha.max(weather_alpha);
    color
}

/// Combines accumulated weather fade colours.
fn combine_fade(weather: &[f32; 4]) -> [f32; 4] {
    let alpha = weather[3];

    if alpha <= f32::EPSILON {
        return [1.0, 1.0, 1.0, 0.0];
    }

    let mut color = [weather[0], weather[1], weather[2], alpha];

    // The retail pass premultiplies the accumulated fade by alpha and then
    // divides by the same alpha; keep the straight colour and alpha.
    for channel in 0..3 {
        let premultiplied = weather[channel] * alpha;
        color[channel] = premultiplied / alpha;
    }

    color
}

/// Selects the time-slot pair and first-slot weight used by image space.
///
/// This follows the image-space weather path's own transition branches,
/// which place the day/high-noon slots in the opposite order to the colour
/// palette blend around noon.
fn slot_blend(hour: f32, timing: Timing, extension: f32) -> SlotBlend {
    let start = (timing.sunrise_begin - extension).max(0.0);
    let end = (timing.sunset_end + extension).min(LAST_HOUR);

    if hour > start && hour < timing.sunrise_end {
        return sunrise_blend(hour, start, timing.sunrise_end);
    }

    if hour > timing.sunrise_end && hour < NOON {
        return between_blend(hour, timing.sunrise_end, NOON, DAY, HIGH_NOON);
    }

    if NOON < hour && hour < timing.sunset_begin {
        return between_blend(hour, NOON, timing.sunset_begin, HIGH_NOON, DAY);
    }

    if hour > timing.sunset_begin && hour < end {
        return sunset_blend(hour, timing.sunset_begin, end);
    }

    let slot = if hour >= end || hour <= start {
        NIGHT
    } else {
        DAY
    };

    SlotBlend {
        first: slot,
        second: None,
        weight: 1.0,
    }
}

/// Blends a named edge slot into the night or day slot across `start..end`.
fn edge_blend(
    hour: f32,
    start: f32,
    end: f32,
    first: usize,
    first_other: usize,
    second_other: usize,
) -> SlotBlend {
    let half = (end - start) * 0.5;
    let middle = start + half;

    if hour < middle {
        return SlotBlend {
            first,
            second: Some(first_other),
            weight: 1.0 - (middle - hour) / half,
        };
    }

    SlotBlend {
        first,
        second: Some(second_other),
        weight: 1.0 - (hour - middle) / half,
    }
}

/// Blends the sunrise, night and day slots around sunrise.
fn sunrise_blend(hour: f32, start: f32, end: f32) -> SlotBlend {
    edge_blend(hour, start, end, SUNRISE, NIGHT, DAY)
}

/// Blends two adjacent daylight slots linearly over `start..end`.
fn between_blend(hour: f32, start: f32, end: f32, first: usize, second: usize) -> SlotBlend {
    let span = end - start;

    SlotBlend {
        first,
        second: Some(second),
        weight: 1.0 - (end - hour) / span,
    }
}

/// Blends the sunset, day and night slots around sunset.
fn sunset_blend(hour: f32, start: f32, end: f32) -> SlotBlend {
    edge_blend(hour, start, end, SUNSET, DAY, NIGHT)
}
