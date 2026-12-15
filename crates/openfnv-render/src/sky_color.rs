//! Blended weather sky colours and palette helpers.

use openfnv_data::{Climate, Weather, WeatherColor, WeatherColors};

use crate::sun::Timing;

/// Sky colours from the active weather, as normalized retail channel values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sky {
    /// Colour at the zenith.
    pub upper: [f32; 3],

    /// Colour at the horizon.
    pub horizon: [f32; 3],

    /// Colour below the horizon.
    pub lower: [f32; 3],

    /// Fog colour used for the clear fallback.
    pub fog: [f32; 3],

    /// Colour applied to the global ambient light.
    pub ambient: [f32; 3],

    /// Colour applied to the sun's directional light.
    pub sunlight: [f32; 3],

    /// Colour applied to the climate star layer.
    pub stars: [f32; 3],
}

impl Default for Sky {
    fn default() -> Self {
        Self::neutral()
    }
}

impl Sky {
    /// Returns the neutral reference sky used when no weather resolves.
    #[must_use]
    pub fn neutral() -> Self {
        Self {
            upper: [0.55, 0.68, 0.82],
            horizon: [0.72, 0.80, 0.88],
            lower: [0.35, 0.38, 0.42],
            fog: [0.55, 0.68, 0.82],
            ambient: [0.25; 3],
            sunlight: [0.75; 3],
            stars: [0.75; 3],
        }
    }

    /// Mixes one atmosphere-dome vertex mask into a normalized RGBA colour.
    ///
    /// The red channel weights [`Self::horizon`], green [`Self::lower`] and
    /// blue [`Self::upper`]. Alpha is the dome's vertical fade, unchanged.
    /// The channel order follows the retail atmosphere mesh and shader colour
    /// assignment.
    #[must_use]
    pub(crate) fn dome_color(self, mask: [f32; 4]) -> [f32; 4] {
        let [horizon, lower, upper, alpha] = mask;
        let mix = |channel: usize| {
            self.horizon[channel] * horizon
                + self.lower[channel] * lower
                + self.upper[channel] * upper
        };

        [mix(0), mix(1), mix(2), alpha]
    }
}

/// Blends two palette slots in the retail color space.
pub(crate) fn blend(colors: WeatherColors, first: usize, second: usize, weight: f32) -> [f32; 3] {
    let first = color(colors.values[first]);
    let second = color(colors.values[second]);

    mix_rgb(first, second, weight)
}

/// Mixes two normalized RGB colours by `weight`.
fn mix_rgb(first: [f32; 3], second: [f32; 3], weight: f32) -> [f32; 3] {
    let inverse = 1.0 - weight;

    [
        first[0] * weight + second[0] * inverse,
        first[1] * weight + second[1] * inverse,
        first[2] * weight + second[2] * inverse,
    ]
}

/// Blends the time-of-day slots and mixes the previous weather by `percent`.
pub(crate) fn blend_pair(
    current: WeatherColors,
    previous: Option<WeatherColors>,
    first: usize,
    second: usize,
    weight: f32,
    percent: f32,
) -> [f32; 3] {
    let current = blend(current, first, second, weight);
    let Some(previous) = previous else {
        return current;
    };
    let previous = blend(previous, first, second, weight);

    mix_rgb(current, previous, percent)
}

/// Normalizes a weather colour byte triple without a gamma conversion.
pub(crate) fn color(value: WeatherColor) -> [f32; 3] {
    let [red, green, blue, _] = value.to_array();

    [
        f32::from(red) / 255.0,
        f32::from(green) / 255.0,
        f32::from(blue) / 255.0,
    ]
}

/// Weather-driven cloud layer inputs for the cloud dome.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct CloudLayer {
    /// Cloud texture path from the weather record, when one is set.
    pub texture: Option<String>,

    /// Incoming texture blend share while a weather change is fading.
    pub texture_blend: Option<f32>,

    /// Blended cloud colour as normalized retail channel values.
    pub color: [f32; 3],

    /// UV scroll speed derived from the weather cloud-speed byte.
    pub speed: f32,
}

/// Extra colour-extension time before sunrise and after sunset, in hours.
pub(crate) const DAYTIME_EXTENSION: f32 = 0.5;

/// Solar noon between the day and high-noon slots.
pub(crate) const NOON: f32 = 12.0;

/// Latest hour the sunset blend may reach.
pub(crate) const LAST_HOUR: f32 = 23.99;

/// Sunrise palette slot.
pub(crate) const SUNRISE: usize = 0;

/// Day palette slot.
pub(crate) const DAY: usize = 1;

/// Sunset palette slot.
pub(crate) const SUNSET: usize = 2;

/// Night palette slot.
pub(crate) const NIGHT: usize = 3;

/// High-noon palette slot.
pub(crate) const HIGH_NOON: usize = 4;

/// Engine default for `fWeatherFlashAmbient` when the setting is absent.
pub(crate) const DEFAULT_FLASH_AMBIENT: f32 = 0.3;

/// Engine default for `fWeatherFlashDirectional` when the setting is absent.
pub(crate) const DEFAULT_FLASH_DIRECTIONAL: f32 = 1.0;

impl Timing {
    /// Reads the climate `TNAM` bytes in 10-minute units.
    pub(crate) fn from_climate(climate: &Climate) -> Self {
        match climate.timing {
            Some(timing) => Self {
                sunrise_begin: f32::from(timing.sunrise_begin) / 6.0,
                sunrise_end: f32::from(timing.sunrise_end) / 6.0,
                sunset_begin: f32::from(timing.sunset_begin) / 6.0,
                sunset_end: f32::from(timing.sunset_end) / 6.0,
            },
            None => Self {
                sunrise_begin: 6.0,
                sunrise_end: 8.0,
                sunset_begin: 18.0,
                sunset_end: 20.0,
            },
        }
    }

    /// Returns the two adjacent slots with the default daytime extension.
    #[cfg(test)]
    pub(crate) fn blend(self, hour: f32) -> (usize, usize, f32) {
        self.blend_with_extension(hour, DAYTIME_EXTENSION)
    }

    /// Returns the two adjacent slots and the first slot's weight.
    pub(crate) fn blend_with_extension(self, hour: f32, extension: f32) -> (usize, usize, f32) {
        let sunrise_begin = (self.sunrise_begin - extension).max(0.0);
        let sunset_end = (self.sunset_end + extension).min(LAST_HOUR);

        if hour > sunrise_begin && hour < self.sunrise_end {
            let half = (self.sunrise_end - sunrise_begin) * 0.5;
            let middle = sunrise_begin + half;

            if hour < middle {
                return (SUNRISE, NIGHT, 1.0 - (middle - hour) / half);
            }

            return (SUNRISE, DAY, 1.0 - (hour - middle) / half);
        }

        if hour >= self.sunrise_end && hour <= NOON {
            let span = NOON - self.sunrise_end;

            return (HIGH_NOON, DAY, 1.0 - (NOON - hour) / span);
        }

        if hour > NOON && hour <= self.sunset_begin {
            let span = self.sunset_begin - NOON;

            return (DAY, HIGH_NOON, 1.0 - (self.sunset_begin - hour) / span);
        }

        if hour > self.sunset_begin && hour < sunset_end {
            let half = (sunset_end - self.sunset_begin) * 0.5;
            let middle = self.sunset_begin + half;

            if hour < middle {
                return (SUNSET, DAY, 1.0 - (middle - hour) / half);
            }

            return (SUNSET, NIGHT, 1.0 - (hour - middle) / half);
        }

        (NIGHT, NIGHT, 1.0)
    }
}

/// Adds the lightning flash and clamps to the active weather byte limits.
pub(crate) fn finish_color(color: [f32; 3], flash: f32, limits: [f32; 3]) -> [f32; 3] {
    if flash > 0.0 {
        [
            (color[0] + flash).clamp(0.0, limits[0]),
            (color[1] + flash).clamp(0.0, limits[1]),
            (color[2] + flash).clamp(0.0, limits[2]),
        ]
    } else {
        [
            color[0].clamp(0.0, 1.0),
            color[1].clamp(0.0, 1.0),
            color[2].clamp(0.0, 1.0),
        ]
    }
}

/// UV turns per second for a full cloud speed byte at full wind.
///
/// Retail scales the weather byte by [`MAX_CLOUD_SPEED`], then multiplies by
/// the wind speed byte and elapsed seconds. Both bytes are normalized over 255.
const MAX_CLOUD_SPEED: f32 = 0.1;

/// Resolves one cloud layer from the current and previous weather records.
///
/// Layers past the weather's layer count reuse layer zero for colour and
/// speed, matching the retail weather accessors. Weathers with no cloud
/// layers use the built-in per-slot colours. During a weather transition a
/// black slot colour takes the other weather's colour. The texture stays
/// indexed by the model layer so a missing weather texture keeps the model
/// default.
pub(crate) fn cloud_layer(
    weather: &Weather,
    previous: Option<&Weather>,
    percent: f32,
    index: usize,
    first: usize,
    second: usize,
    weight: f32,
) -> CloudLayer {
    let wind = f32::from(weather.weather_data[0]) / 255.0;
    let source = cloud_source(weather, index);
    let previous_source = previous.map(|previous| cloud_source(previous, index));
    let previous_speed = previous
        .zip(previous_source)
        .map(|(previous, source)| f32::from(previous.cloud_layer_speeds[source]) / 255.0);
    let current_speed = f32::from(weather.cloud_layer_speeds[source]) / 255.0;
    let speed = previous_speed.map_or(current_speed, |previous| {
        current_speed * percent + previous * (1.0 - percent)
    });

    CloudLayer {
        texture: weather.cloud_textures[index]
            .clone()
            .filter(|path| !path.is_empty()),
        texture_blend: previous.map(|_| percent.clamp(0.0, 1.0)),
        color: cloud_color(weather, previous, percent, index, first, second, weight),
        speed: speed * MAX_CLOUD_SPEED * wind,
    }
}

/// Blends one layer's cloud colour, including zero-layer defaults and the
/// transition fallback for an all-zero slot colour.
fn cloud_color(
    weather: &Weather,
    previous: Option<&Weather>,
    percent: f32,
    index: usize,
    first: usize,
    second: usize,
    weight: f32,
) -> [f32; 3] {
    let mut current_first = cloud_color_at(weather, index, first);
    let mut current_second = cloud_color_at(weather, index, second);
    let Some(previous) = previous else {
        return blend_cloud_slots(current_first, current_second, weight);
    };
    let mut previous_first = cloud_color_at(previous, index, first);
    let mut previous_second = cloud_color_at(previous, index, second);

    if is_black(current_first) {
        current_first = previous_first;
    }

    if is_black(current_second) {
        current_second = previous_second;
    }

    if is_black(previous_first) {
        previous_first = current_first;
    }

    if is_black(previous_second) {
        previous_second = current_second;
    }

    let current = blend_cloud_slots(current_first, current_second, weight);
    let previous = blend_cloud_slots(previous_first, previous_second, weight);

    mix_rgb(current, previous, percent)
}

/// Blends the two adjacent time-slot colours for one weather.
fn blend_cloud_slots(first: WeatherColor, second: WeatherColor, weight: f32) -> [f32; 3] {
    mix_rgb(color(first), color(second), weight)
}

/// Returns one cloud layer's stored colour for a time slot, or the built-in
/// default colour when the weather has zero cloud layers.
pub(crate) fn cloud_color_at(weather: &Weather, index: usize, slot: usize) -> WeatherColor {
    let layers = weather.cloud_layer_count as usize;

    if layers == 0 {
        return match slot {
            0 => WeatherColor {
                red: 0x46,
                green: 0x4b,
                blue: 0x5b,
                alpha: 0,
            },
            1 => WeatherColor {
                red: 0x9b,
                green: 0x9b,
                blue: 0x9b,
                alpha: 0,
            },
            3 => WeatherColor {
                red: 0x0f,
                green: 0x14,
                blue: 0x1c,
                alpha: 0,
            },
            _ => WeatherColor {
                red: 0x53,
                green: 0x59,
                blue: 0x6c,
                alpha: 0,
            },
        };
    }

    let layer = if index >= layers { 0 } else { index };

    weather.cloud_colors[layer].values[slot]
}

/// Returns whether a packed weather colour is exactly black.
fn is_black(color: WeatherColor) -> bool {
    color == WeatherColor::default()
}

/// Returns the cloud layer source index, wrapping past the layer count to layer zero.
fn cloud_source(weather: &Weather, index: usize) -> usize {
    let layers = weather.cloud_layer_count as usize;

    if layers > 0 && index >= layers {
        0
    } else {
        index
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colors(value: u8) -> WeatherColors {
        WeatherColors {
            values: [WeatherColor {
                red: value,
                green: value,
                blue: value,
                alpha: 0,
            }; 6],
        }
    }

    #[test]
    fn previous_weather_blends_by_the_transition_percent() {
        let mixed = blend_pair(colors(255), Some(colors(0)), 1, 1, 1.0, 0.25);

        assert!((mixed[0] - 0.25).abs() < 1e-6, "{mixed:?}");
        assert!((mixed[1] - 0.25).abs() < 1e-6);
        assert!((mixed[2] - 0.25).abs() < 1e-6);
    }

    #[test]
    fn flash_adds_before_clamping_to_weather_limits() {
        assert_eq!(
            finish_color([0.5, 0.25, 0.0], 0.25, [1.0, 1.0, 1.0]),
            [0.75, 0.5, 0.25]
        );
        assert_eq!(
            finish_color([0.5, 0.25, 0.0], 0.25, [0.6, 0.3, 0.2]),
            [0.6, 0.3, 0.2]
        );
        assert_eq!(
            finish_color([1.5, -0.5, 0.5], 0.0, [1.0, 1.0, 1.0]),
            [1.0, 0.0, 0.5]
        );
    }
}
