//! Blended weather sky colours and palette helpers.

use openfnv_core::{Rgb, Rgba};
use openfnv_data::{
    ByteRgba, Climate, CloudLayerColors, CloudLayerSpeeds, CloudTextures, Weather, WeatherColors,
    WeatherSlot,
};

use crate::sky::atmosphere::cloud_scroll::CloudScrollSpeed;
use crate::sky::celestial::sun::Timing;
pub(crate) use crate::sky::celestial::sun::WeatherBlend;

/// Sky colours from the active weather, as normalized retail channel values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sky {
    /// Colour at the zenith.
    pub upper: Rgb,

    /// Colour at the horizon.
    ///
    /// Blended from the weather horizon slot and used for the horizon band of
    /// the sky dome.
    pub horizon: Rgb,

    /// Colour below the horizon.
    pub lower: Rgb,

    /// Fog colour used for the clear fallback.
    pub fog: Rgb,

    /// Colour applied to the global ambient light.
    pub ambient: Rgb,

    /// Colour applied to the sun's directional light.
    pub sunlight: Rgb,

    /// Colour applied to the climate star layer.
    pub stars: Rgb,
}

impl Default for Sky {
    fn default() -> Self {
        Self::neutral()
    }
}

impl Sky {
    /// Returns the neutral sunlight and star reference colour.
    #[must_use]
    pub(crate) const fn neutral_sunlight() -> Rgb {
        Rgb::new(0.75, 0.75, 0.75)
    }

    /// Returns the neutral reference sky used when no weather resolves.
    #[must_use]
    pub fn neutral() -> Self {
        Self {
            upper: Rgb::new(0.55, 0.68, 0.82),
            horizon: Rgb::new(0.72, 0.80, 0.88),
            lower: Rgb::new(0.35, 0.38, 0.42),
            fog: Rgb::new(0.55, 0.68, 0.82),
            ambient: Rgb::new(0.25, 0.25, 0.25),
            sunlight: crate::sky::Sky::neutral_sunlight(),
            stars: crate::sky::Sky::neutral_sunlight(),
        }
    }

    /// Mixes one atmosphere-dome vertex mask into a normalized RGBA colour.
    ///
    /// The red channel weights [`Self::horizon`], green [`Self::lower`] and
    /// blue [`Self::upper`]. Alpha is the dome's vertical fade, unchanged.
    /// The channel order follows the retail atmosphere mesh and shader colour
    /// assignment.
    #[must_use]
    pub(crate) fn dome_color(self, mask: Rgba) -> Rgba {
        Rgba::new(
            self.horizon.red * mask.red + self.lower.red * mask.green + self.upper.red * mask.blue,
            self.horizon.green * mask.red
                + self.lower.green * mask.green
                + self.upper.green * mask.blue,
            self.horizon.blue * mask.red
                + self.lower.blue * mask.green
                + self.upper.blue * mask.blue,
            mask.alpha,
        )
    }
}

/// Blends two palette slots in the retail color space.
pub(crate) fn blend_colors(colors: WeatherColors, mix: WeatherBlend) -> Rgb {
    let first = color(colors.get(mix.first));
    let second = color(colors.get(mix.second));

    mix_rgb(first, second, mix.weight.value())
}

/// Mixes two normalized RGB colours by `weight`.
fn mix_rgb(first: Rgb, second: Rgb, weight: f32) -> Rgb {
    let inverse = 1.0 - weight;

    Rgb::new(
        first.red * weight + second.red * inverse,
        first.green * weight + second.green * inverse,
        first.blue * weight + second.blue * inverse,
    )
}

/// Blends the time-of-day slots and mixes the previous weather by `percent`.
pub(crate) fn blend_pair(
    current: WeatherColors,
    previous: Option<WeatherColors>,
    mix: WeatherBlend,
    percent: f32,
) -> Rgb {
    let current = blend_colors(current, mix);
    let Some(previous) = previous else {
        return current;
    };
    let previous = blend_colors(previous, mix);

    mix_rgb(current, previous, percent)
}

/// Normalizes a weather colour byte triple without a gamma conversion.
pub(crate) fn color(value: ByteRgba) -> Rgb {
    Rgb::new(
        f32::from(value.red) / 255.0,
        f32::from(value.green) / 255.0,
        f32::from(value.blue) / 255.0,
    )
}

/// Weather-driven cloud layer inputs for the cloud dome.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct CloudLayer {
    /// Cloud texture path from the weather record, when one is set.
    pub texture: Option<String>,

    /// Incoming texture blend share while a weather change is fading.
    pub texture_blend: Option<f32>,

    /// Blended cloud colour as normalized retail channel values.
    pub color: Rgb,

    /// UV scroll speed derived from the weather cloud-speed byte.
    pub speed: CloudScrollSpeed,
}

/// Four resolved cloud layers in model order.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct CloudLayerSet {
    /// First cloud layer.
    pub first_layer: CloudLayer,

    /// Second cloud layer.
    pub second_layer: CloudLayer,

    /// Third cloud layer.
    pub third_layer: CloudLayer,

    /// Fourth cloud layer.
    pub fourth_layer: CloudLayer,
}

/// Extra colour-extension time before sunrise and after sunset, in hours.
pub(crate) const DAYTIME_EXTENSION: f32 = 0.5;

/// Solar noon between the day and high-noon slots.
pub(crate) const NOON: f32 = 12.0;

/// Latest hour the sunset blend may reach.
pub(crate) const LAST_HOUR: f32 = 23.99;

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
    pub(crate) fn blend(self, hour: f32) -> WeatherBlend {
        self.blend_with_extension(hour, DAYTIME_EXTENSION)
    }

    /// Returns the two adjacent slots and the first slot's weight.
    pub(crate) fn blend_with_extension(self, hour: f32, extension: f32) -> WeatherBlend {
        let sunrise_begin = (self.sunrise_begin - extension).max(0.0);
        let sunset_end = (self.sunset_end + extension).min(LAST_HOUR);

        if hour > sunrise_begin && hour < self.sunrise_end {
            let half = (self.sunrise_end - sunrise_begin) * 0.5;
            let middle = sunrise_begin + half;

            if hour < middle {
                return WeatherBlend::new(
                    WeatherSlot::Sunrise,
                    WeatherSlot::Night,
                    1.0 - (middle - hour) / half,
                );
            }

            return WeatherBlend::new(
                WeatherSlot::Sunrise,
                WeatherSlot::Day,
                1.0 - (hour - middle) / half,
            );
        }

        if hour >= self.sunrise_end && hour <= NOON {
            let span = NOON - self.sunrise_end;

            return WeatherBlend::new(
                WeatherSlot::HighNoon,
                WeatherSlot::Day,
                1.0 - (NOON - hour) / span,
            );
        }

        if hour > NOON && hour <= self.sunset_begin {
            let span = self.sunset_begin - NOON;

            return WeatherBlend::new(
                WeatherSlot::Day,
                WeatherSlot::HighNoon,
                1.0 - (self.sunset_begin - hour) / span,
            );
        }

        if hour > self.sunset_begin && hour < sunset_end {
            let half = (sunset_end - self.sunset_begin) * 0.5;
            let middle = self.sunset_begin + half;

            if hour < middle {
                return WeatherBlend::new(
                    WeatherSlot::Sunset,
                    WeatherSlot::Day,
                    1.0 - (middle - hour) / half,
                );
            }

            return WeatherBlend::new(
                WeatherSlot::Sunset,
                WeatherSlot::Night,
                1.0 - (hour - middle) / half,
            );
        }

        WeatherBlend::new(WeatherSlot::Night, WeatherSlot::Night, 1.0)
    }
}

/// Adds the lightning flash and clamps to the active weather byte limits.
pub(crate) fn finish_color(color: Rgb, flash: f32, limits: Rgb) -> Rgb {
    if flash > 0.0 {
        Rgb::new(
            (color.red + flash).clamp(0.0, limits.red),
            (color.green + flash).clamp(0.0, limits.green),
            (color.blue + flash).clamp(0.0, limits.blue),
        )
    } else {
        Rgb::new(
            color.red.clamp(0.0, 1.0),
            color.green.clamp(0.0, 1.0),
            color.blue.clamp(0.0, 1.0),
        )
    }
}

/// UV turns per second for a full cloud speed byte at full wind.
///
/// Retail scales the weather byte by [`MAX_CLOUD_SPEED`], then multiplies by
/// the wind speed byte and elapsed seconds. Both bytes are normalized over 255.
const MAX_CLOUD_SPEED: f32 = 0.1;

impl CloudLayer {
    /// Resolves one cloud layer from the current and previous weather records.
    ///
    /// Layers past the weather's layer count reuse layer zero for colour and
    /// speed, matching the retail weather accessors. Weathers with no cloud
    /// layers use the built-in per-slot colours. During a weather transition a
    /// black slot colour takes the other weather's colour. The texture stays
    /// indexed by the model layer so a missing weather texture keeps the model
    /// default.
    pub(crate) fn from_weather(
        weather: &Weather,
        previous: Option<&Weather>,
        percent: f32,
        index: usize,
        blend: WeatherBlend,
    ) -> Self {
        let wind = f32::from(weather.packed.wind_speed()) / 255.0;
        let source = cloud_source(weather, index);
        let previous_source = previous.map(|previous| cloud_source(previous, index));
        let previous_speed = previous.zip(previous_source).map(|(previous, source)| {
            f32::from(layer_speed(previous.cloud_layer_speeds, source)) / 255.0
        });
        let current_speed = f32::from(layer_speed(weather.cloud_layer_speeds, source)) / 255.0;
        let speed = previous_speed.map_or(current_speed, |previous| {
            current_speed * percent + previous * (1.0 - percent)
        });

        Self {
            texture: layer_texture(&weather.cloud_textures, index)
                .clone()
                .filter(|path| !path.is_empty()),
            texture_blend: previous.map(|_| percent.clamp(0.0, 1.0)),
            color: cloud_color(weather, previous, percent, index, blend),
            speed: CloudScrollSpeed::new(speed * MAX_CLOUD_SPEED * wind),
        }
    }
}

/// Blends one layer's cloud colour, including zero-layer defaults and the
/// transition fallback for an all-zero slot colour.
fn cloud_color(
    weather: &Weather,
    previous: Option<&Weather>,
    percent: f32,
    index: usize,
    blend: WeatherBlend,
) -> Rgb {
    let mut current_first = cloud_color_at(weather, index, blend.first);
    let mut current_second = cloud_color_at(weather, index, blend.second);
    let Some(previous) = previous else {
        return blend_cloud_slots(current_first, current_second, blend.weight.value());
    };
    let mut previous_first = cloud_color_at(previous, index, blend.first);
    let mut previous_second = cloud_color_at(previous, index, blend.second);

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

    let current = blend_cloud_slots(current_first, current_second, blend.weight.value());
    let previous = blend_cloud_slots(previous_first, previous_second, blend.weight.value());

    mix_rgb(current, previous, percent)
}

/// Blends the two adjacent time-slot colours for one weather.
fn blend_cloud_slots(first: ByteRgba, second: ByteRgba, weight: f32) -> Rgb {
    mix_rgb(color(first), color(second), weight)
}

/// Returns one cloud layer's stored colour for a time slot, or the built-in
/// default colour when the weather has zero cloud layers.
pub(crate) fn cloud_color_at(weather: &Weather, index: usize, slot: WeatherSlot) -> ByteRgba {
    let layers = weather.cloud_layer_count.value() as usize;

    if layers == 0 {
        return match slot {
            WeatherSlot::Sunrise => ByteRgba {
                red: 0x46,
                green: 0x4b,
                blue: 0x5b,
                alpha: 0,
            },
            WeatherSlot::Day => ByteRgba {
                red: 0x9b,
                green: 0x9b,
                blue: 0x9b,
                alpha: 0,
            },
            WeatherSlot::Night => ByteRgba {
                red: 0x0f,
                green: 0x14,
                blue: 0x1c,
                alpha: 0,
            },
            _ => ByteRgba {
                red: 0x53,
                green: 0x59,
                blue: 0x6c,
                alpha: 0,
            },
        };
    }

    let layer = if index >= layers { 0 } else { index };

    layer_colors(weather.cloud_colors, layer).get(slot)
}

/// Returns one named cloud layer's scroll speed.
fn layer_speed(layers: CloudLayerSpeeds, index: usize) -> u8 {
    match index {
        0 => layers.first_layer,
        1 => layers.second_layer,
        2 => layers.third_layer,
        _ => layers.fourth_layer,
    }
}

/// Returns one named cloud layer's colour group.
fn layer_colors(layers: CloudLayerColors, index: usize) -> WeatherColors {
    match index {
        0 => layers.first_layer,
        1 => layers.second_layer,
        2 => layers.third_layer,
        _ => layers.fourth_layer,
    }
}

/// Borrows one named cloud layer's texture path.
fn layer_texture(layers: &CloudTextures, index: usize) -> &Option<String> {
    match index {
        0 => &layers.first_layer,
        1 => &layers.second_layer,
        2 => &layers.third_layer,
        _ => &layers.fourth_layer,
    }
}

/// Returns whether a packed weather colour is exactly black.
fn is_black(color: ByteRgba) -> bool {
    color == ByteRgba::default()
}

/// Returns the cloud layer source index, wrapping past the layer count to layer zero.
fn cloud_source(weather: &Weather, index: usize) -> usize {
    let layers = weather.cloud_layer_count.value() as usize;

    if layers > 0 && index >= layers {
        0
    } else {
        index
    }
}

#[cfg(test)]
mod tests;
