//! Exterior weather distance fog from the weather `FNAM` table.

use openfnv_core::Rgb;
use openfnv_data::Weather;

use crate::sky::atmosphere::interior::InteriorFog;
use crate::sky::celestial::sun::Timing;

/// Generic distance-fog inputs written into the camera fog uniform.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FogValues {
    /// Fog colour in normalized RGB.
    pub color: Rgb,

    /// Distance where fog begins, in world units.
    pub near: f32,

    /// Distance where fog is fully opaque, in world units.
    pub far: f32,

    /// Falloff exponent applied to the normalised fog distance.
    pub power: f32,
}

impl From<InteriorFog> for FogValues {
    fn from(value: InteriorFog) -> Self {
        Self {
            color: value.color,
            near: value.near,
            far: value.far,
            power: value.power,
        }
    }
}

/// Resolved exterior weather fog for one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ExteriorFog {
    /// Blended fog colour in normalized RGB.
    pub color: Rgb,

    /// Near distance blended between day and night and weather pair.
    pub near: f32,

    /// Far distance blended between day and night and weather pair.
    pub far: f32,

    /// Falloff power blended between day and night and weather pair.
    pub power: f32,
}

impl From<ExteriorFog> for FogValues {
    fn from(value: ExteriorFog) -> Self {
        Self {
            color: value.color,
            near: value.near,
            far: value.far,
            power: value.power,
        }
    }
}

impl ExteriorFog {
    /// Blends the day/night fog table of the current and previous weather.
    #[must_use]
    pub(crate) fn resolve(
        weather: &Weather,
        previous: Option<&Weather>,
        percent: f32,
        hour: f32,
        timing: Timing,
        extension: f32,
        color: Rgb,
    ) -> Self {
        let day = day_factor(hour, timing, extension);
        let current = sample(weather, day);
        let distances = match previous {
            Some(previous) => {
                let previous = sample(previous, day);

                FogDistances {
                    near: current.near * percent + previous.near * (1.0 - percent),
                    far: current.far * percent + previous.far * (1.0 - percent),
                    power: current.power * percent + previous.power * (1.0 - percent),
                }
            }
            None => current,
        };

        Self {
            color,
            near: distances.near,
            far: distances.far,
            power: distances.power,
        }
    }
}

/// Day-factor fog distances and falloff for one weather record.
#[derive(Clone, Copy, Debug, PartialEq)]
struct FogDistances {
    /// Distance where fog begins, in world units.
    near: f32,

    /// Distance where fog is fully opaque, in world units.
    far: f32,

    /// Falloff exponent applied to the normalised fog distance.
    power: f32,
}

/// Returns day-factor fog values for one weather.
fn sample(weather: &Weather, day: f32) -> FogDistances {
    let night = 1.0 - day;
    let fog = weather.fog_data;

    FogDistances {
        near: fog.day_near * day + fog.night_near * night,
        far: fog.day_far * day + fog.night_far * night,
        power: fog.day_power * day + fog.night_power * night,
    }
}

/// Returns the share of day in `0..=1` from the extended sunrise and sunset windows.
pub(crate) fn day_factor(hour: f32, timing: Timing, extension: f32) -> f32 {
    let sunrise_begin = (timing.sunrise_begin - extension).max(0.0);
    let sunset_end = (timing.sunset_end + extension).min(23.99);

    if hour > sunrise_begin && hour < timing.sunrise_end {
        let span = timing.sunrise_end - sunrise_begin;

        if span > f32::EPSILON {
            return (hour - sunrise_begin) / span;
        }
    } else if hour >= timing.sunrise_end && hour <= timing.sunset_begin {
        return 1.0;
    } else if hour > timing.sunset_begin && hour < sunset_end {
        let span = sunset_end - timing.sunset_begin;

        if span > f32::EPSILON {
            return 1.0 - (hour - timing.sunset_begin) / span;
        }
    }

    0.0
}

#[cfg(test)]
mod tests;
