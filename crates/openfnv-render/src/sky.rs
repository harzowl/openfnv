//! Weather-derived sky colours and the gradient pass.

use openfnv_data::{CellLighting, Climate, Weather, WeatherColor, WeatherColors};
use openfnv_world::{CellHandle, World};

use crate::sun::{SunLook, Timing};

/// Extra colour-extension time before sunrise and after sunset, in hours.
const DAYTIME_EXTENSION: f32 = 0.5;

/// Solar noon between the day and high-noon slots.
const NOON: f32 = 12.0;

/// Latest hour the sunset blend may reach.
const LAST_HOUR: f32 = 23.99;

/// Scale for cell lighting until point lights and emissive surfaces land.
// TODO(#217): replace with the real interior light path.
const INTERIOR_LIGHT_SCALE: f32 = 4.0;

/// Sunrise palette slot.
const SUNRISE: usize = 0;

/// Day palette slot.
const DAY: usize = 1;

/// Sunset palette slot.
const SUNSET: usize = 2;

/// Night palette slot.
const NIGHT: usize = 3;

/// High-noon palette slot.
const HIGH_NOON: usize = 4;

impl Timing {
    /// Reads the climate `TNAM` bytes in 10-minute units.
    fn from_climate(climate: &Climate) -> Self {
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
    fn blend(self, hour: f32) -> (usize, usize, f32) {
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

/// Full sky look for the dome and clouds.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SkyLook {
    /// Blended lighting and atmosphere colours.
    pub sky: Sky,

    /// Cloud layers in NIF order.
    pub clouds: [CloudLayer; 4],

    /// Whether the cell is interior and should hide the sky dome.
    pub interior: bool,

    /// Directional light, sun billboard and climate texture inputs.
    pub sun_look: SunLook,
}

/// UV turns per second for a full cloud speed byte at full wind.
///
/// Retail scales the weather byte by [`MAX_CLOUD_SPEED`], then multiplies by
/// the wind speed byte and elapsed seconds. Both bytes are normalized over 255.
const MAX_CLOUD_SPEED: f32 = 0.1;

impl SkyLook {
    /// Returns the neutral look when no weather resolves.
    #[must_use]
    pub(crate) fn neutral() -> Self {
        Self {
            sky: Sky::neutral(),
            clouds: std::array::from_fn(|_| CloudLayer::default()),
            interior: false,
            sun_look: SunLook::neutral(),
        }
    }

    /// Resolves the full sky look for a game hour from the cell weather.
    #[must_use]
    pub(crate) fn for_cell(world: &World, cell: CellHandle, hour: f32) -> Option<Self> {
        let cell = world.cell(cell)?;
        let Some(worldspace) = cell.worldspace() else {
            return Some(Self {
                sky: Sky::interior(cell.lighting()),
                clouds: std::array::from_fn(|_| CloudLayer::default()),
                interior: true,
                sun_look: SunLook::interior(cell.lighting()),
            });
        };
        let climate = world.worldspace_data(worldspace)?.climate?;
        let climate_form = world.form(climate)?;
        let climate_data = world.climate_data(climate_form)?;
        let weather = world.active_weather(climate_form)?;
        let timing = Timing::from_climate(climate_data);
        let (first, second, weight) = timing.blend(hour);
        let clouds =
            std::array::from_fn(|index| cloud_layer(weather, index, first, second, weight));
        let sun_color = blend(weather.sun, first, second, weight);
        let sun_look = SunLook::resolve(world, climate_data, weather, timing, hour, sun_color);

        Some(Self {
            sky: Sky {
                upper: blend(weather.sky_upper, first, second, weight),
                horizon: blend(weather.horizon, first, second, weight),
                lower: blend(weather.sky_lower, first, second, weight),
                fog: blend(weather.fog, first, second, weight),
                ambient: blend(weather.ambient, first, second, weight),
                sunlight: blend(weather.sunlight, first, second, weight),
            },
            clouds,
            interior: false,
            sun_look,
        })
    }
}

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

    /// Returns the interior sky from the cell lighting.
    ///
    /// Without cell lighting the fog turns black while ambient and sunlight
    /// keep their neutral values.
    #[must_use]
    pub fn interior(lighting: Option<CellLighting>) -> Self {
        let Some(lighting) = lighting else {
            return Self {
                upper: [0.0; 3],
                horizon: [0.0; 3],
                lower: [0.0; 3],
                fog: [0.0; 3],
                ambient: [0.25; 3],
                sunlight: [0.75; 3],
            };
        };
        let fog = color(lighting.fog);
        let scale = |value: [f32; 3]| value.map(|channel| channel * INTERIOR_LIGHT_SCALE);

        Self {
            upper: fog,
            horizon: fog,
            lower: fog,
            fog,
            ambient: scale(color(lighting.ambient)),
            sunlight: scale(color(lighting.directional)),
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

    /// Resolves the sky for a game hour from the cell worldspace weather.
    ///
    /// Interior cells always resolve from their lighting. Exteriors return
    /// `None` when the worldspace data, climate form, active weather or climate
    /// record is missing.
    #[must_use]
    pub fn for_cell(world: &World, cell: CellHandle, hour: f32) -> Option<Self> {
        SkyLook::for_cell(world, cell, hour).map(|look| look.sky)
    }
}

/// Resolves one cloud layer from the weather record.
///
/// Layers past the weather's layer count reuse layer zero for colour and
/// speed, matching the retail weather accessors. The texture stays indexed by
/// the model layer so a missing weather texture keeps the model default.
fn cloud_layer(
    weather: &Weather,
    index: usize,
    first: usize,
    second: usize,
    weight: f32,
) -> CloudLayer {
    let layers = weather.cloud_layer_count as usize;
    let source = if layers > 0 && index >= layers {
        0
    } else {
        index
    };
    let wind = f32::from(weather.weather_data[0]) / 255.0;

    CloudLayer {
        texture: weather.cloud_textures[index].clone(),
        color: blend(weather.cloud_colors[source], first, second, weight),
        speed: f32::from(weather.cloud_layer_speeds[source]) / 255.0 * MAX_CLOUD_SPEED * wind,
    }
}

/// Blends two palette slots in linear space.
fn blend(colors: WeatherColors, first: usize, second: usize, weight: f32) -> [f32; 3] {
    let first = color(colors.values[first]);
    let second = color(colors.values[second]);

    [
        first[0] * weight + second[0] * (1.0 - weight),
        first[1] * weight + second[1] * (1.0 - weight),
        first[2] * weight + second[2] * (1.0 - weight),
    ]
}

/// Converts a weather colour into linear RGB.
fn color(value: WeatherColor) -> [f32; 3] {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neutral_colours_are_linear() {
        let sky = Sky::neutral();

        assert!(sky.upper[2] > sky.upper[0]);
        assert!(sky.horizon[0] > sky.upper[0]);
        assert!(sky.lower[0] < sky.horizon[0]);
    }

    #[test]
    fn dawn_blends_night_into_day() {
        let timing = Timing {
            sunrise_begin: 6.0,
            sunrise_end: 8.0,
            sunset_begin: 18.0,
            sunset_end: 20.0,
        };

        let (first, second, weight) = timing.blend(5.6);

        assert_eq!((first, second), (SUNRISE, NIGHT));
        assert!(weight > 0.0 && weight < 0.2, "{weight}");

        let (first, second, weight) = timing.blend(7.0);

        assert_eq!((first, second), (SUNRISE, DAY));
        assert!((weight - 0.8).abs() < 0.01, "{weight}");
    }

    #[test]
    fn day_and_night_slots_follow_noon_and_sunset() {
        let timing = Timing {
            sunrise_begin: 6.0,
            sunrise_end: 8.0,
            sunset_begin: 18.0,
            sunset_end: 20.0,
        };

        assert_eq!(timing.blend(12.0), (HIGH_NOON, DAY, 1.0));
        assert_eq!(timing.blend(15.0), (DAY, HIGH_NOON, 0.5));

        let (first, second, weight) = timing.blend(18.5);

        assert_eq!((first, second), (SUNSET, DAY));
        assert!((weight - 0.4).abs() < 0.01, "{weight}");

        assert_eq!(timing.blend(22.0), (NIGHT, NIGHT, 1.0));
    }

    #[test]
    fn atmosphere_masks_select_weather_colours() {
        let sky = Sky {
            upper: [0.1, 0.2, 0.3],
            horizon: [0.4, 0.5, 0.6],
            lower: [0.7, 0.8, 0.9],
            fog: [0.0; 3],
            ambient: [0.0; 3],
            sunlight: [0.0; 3],
        };

        assert_eq!(sky.dome_color([1.0, 0.0, 0.0, 0.5]), [0.7, 0.8, 0.9, 0.5]);
        assert_eq!(sky.dome_color([0.0, 1.0, 0.0, 0.75]), [0.4, 0.5, 0.6, 0.75]);
        assert_eq!(sky.dome_color([0.0, 0.0, 1.0, 1.0]), [0.1, 0.2, 0.3, 1.0]);

        let mixed = sky.dome_color([0.25, 0.25, 0.5, 1.0]);

        for (value, expected) in mixed[..3].iter().zip([0.325, 0.425, 0.525]) {
            assert!((value - expected).abs() < 1e-6, "{value}");
        }
    }

    #[test]
    fn cloud_layers_wrap_and_scale_with_wind() {
        let mut weather = Weather {
            cloud_layer_count: 3,
            cloud_layer_speeds: [255, 128, 0, 255],
            weather_data: [255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            ..Weather::default()
        };
        weather.cloud_colors[0].values[DAY] = WeatherColor {
            red: 255,
            green: 0,
            blue: 0,
            alpha: 0,
        };
        weather.cloud_colors[3].values[DAY] = WeatherColor {
            red: 0,
            green: 255,
            blue: 0,
            alpha: 0,
        };
        weather.cloud_textures[3] = Some("sky\\lower.dds".to_string());

        let first = cloud_layer(&weather, 0, DAY, DAY, 1.0);
        let third = cloud_layer(&weather, 3, DAY, DAY, 1.0);

        assert_eq!(first.color, [1.0, 0.0, 0.0]);
        assert!((first.speed - 0.1).abs() < 1e-6, "{}", first.speed);
        assert_eq!(third.color, [1.0, 0.0, 0.0]);
        assert!((third.speed - 0.1).abs() < 1e-6, "{}", third.speed);
        assert_eq!(third.texture.as_deref(), Some("sky\\lower.dds"));

        let half_wind = Weather {
            weather_data: [128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            ..weather
        };
        let slow = cloud_layer(&half_wind, 1, DAY, DAY, 1.0);

        assert!((slow.speed - 0.1 * 128.0 / 255.0 * 128.0 / 255.0).abs() < 1e-6);
    }

    #[test]
    fn weather_colours_convert_from_srgb() {
        let value = WeatherColor {
            red: 255,
            green: 128,
            blue: 0,
            alpha: 0,
        };

        assert!((color(value)[0] - 1.0).abs() < 1e-6);
        assert!((color(value)[1] - 0.215_86).abs() < 1e-4);
        assert!(color(value)[2].abs() < 1e-6);
    }
}
