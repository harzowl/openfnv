//! Blended weather sky colours and palette helpers.

use openfnv_data::{Climate, Weather, WeatherColor, WeatherColors};

use crate::sun::Timing;

/// Sky colours from the active weather, in linear RGB.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sky {
    /// Colour at the zenith.
    pub upper: [f32; 3],

    /// Colour at the horizon, blended between upper and lower.
    pub horizon: [f32; 3],

    /// Colour below the horizon.
    pub lower: [f32; 3],

    /// Fog colour used for the clear fallback.
    pub fog: [f32; 3],

    /// Colour applied to the global ambient light.
    pub ambient: [f32; 3],

    /// Colour applied to the sun's directional light.
    pub sunlight: [f32; 3],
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
            upper: linear(0.55, 0.68, 0.82),
            horizon: linear(0.72, 0.80, 0.88),
            lower: linear(0.35, 0.38, 0.42),
            fog: linear(0.55, 0.68, 0.82),
            ambient: [0.25; 3],
            sunlight: [0.75; 3],
        }
    }

    /// Mixes one atmosphere-dome vertex mask into a linear RGBA colour.
    ///
    /// The red channel weights [`Self::lower`], green [`Self::horizon`] and
    /// blue [`Self::upper`]. Alpha is the dome's vertical fade, unchanged.
    /// Retail masks sum to one on every vertex, so the result is already a
    /// blend of the three weather colours.
    #[must_use]
    pub(crate) fn dome_color(self, mask: [f32; 4]) -> [f32; 4] {
        let [lower, horizon, upper, alpha] = mask;
        let mix = |channel: usize| {
            self.lower[channel] * lower
                + self.horizon[channel] * horizon
                + self.upper[channel] * upper
        };

        [mix(0), mix(1), mix(2), alpha]
    }
}

/// Blends two palette slots in linear space.
pub(crate) fn blend(colors: WeatherColors, first: usize, second: usize, weight: f32) -> [f32; 3] {
    let first = color(colors.values[first]);
    let second = color(colors.values[second]);

    [
        first[0] * weight + second[0] * (1.0 - weight),
        first[1] * weight + second[1] * (1.0 - weight),
        first[2] * weight + second[2] * (1.0 - weight),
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

    [
        current[0] * percent + previous[0] * (1.0 - percent),
        current[1] * percent + previous[1] * (1.0 - percent),
        current[2] * percent + previous[2] * (1.0 - percent),
    ]
}

/// Converts a weather colour into linear RGB.
pub(crate) fn color(value: WeatherColor) -> [f32; 3] {
    let [red, green, blue, _] = value.to_array();

    linear(
        f32::from(red) / 255.0,
        f32::from(green) / 255.0,
        f32::from(blue) / 255.0,
    )
}

/// Converts an sRGB triple into linear RGB.
fn linear(red: f32, green: f32, blue: f32) -> [f32; 3] {
    [channel(red), channel(green), channel(blue)]
}

/// Converts one sRGB channel into linear space.
fn channel(value: f32) -> f32 {
    if value <= 0.040_45 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

/// Weather-driven cloud layer inputs for the cloud dome.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct CloudLayer {
    /// Cloud texture path from the weather record, when one is set.
    pub texture: Option<String>,

    /// Blended cloud colour in linear RGB.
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

    /// Returns the two adjacent slots and the first slot's weight.
    pub(crate) fn blend(self, hour: f32) -> (usize, usize, f32) {
        let sunrise_begin = (self.sunrise_begin - DAYTIME_EXTENSION).max(0.0);
        let sunset_end = (self.sunset_end + DAYTIME_EXTENSION).min(LAST_HOUR);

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
/// speed, matching the retail weather accessors. The texture stays indexed by
/// the model layer so a missing weather texture keeps the model default.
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
        texture: weather.cloud_textures[index].clone(),
        color: blend_pair(
            weather.cloud_colors[source],
            previous
                .zip(previous_source)
                .map(|(weather, source)| weather.cloud_colors[source]),
            first,
            second,
            weight,
            percent,
        ),
        speed: speed * MAX_CLOUD_SPEED * wind,
    }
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
