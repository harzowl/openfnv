//! Exterior weather distance fog from the weather `FNAM` table.

use openfnv_core::Rgb;
use openfnv_data::Weather;

use crate::sky::atmosphere::fog::{FogDistances, FogValues};
use crate::sky::celestial::sun::Timing;

/// Resolved exterior weather fog for one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ExteriorFog {
    /// Blended fog colour and distances.
    values: FogValues,
}

impl ExteriorFog {
    /// Returns the resolved fog colour and distances.
    #[must_use]
    pub(crate) const fn values(self) -> FogValues {
        self.values
    }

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

                current.blend(previous, percent)
            }
            None => current,
        };

        Self {
            values: FogValues::new(color, distances),
        }
    }
}

impl From<ExteriorFog> for FogValues {
    fn from(value: ExteriorFog) -> Self {
        value.values()
    }
}

/// Returns day-factor fog values for one weather.
fn sample(weather: &Weather, day: f32) -> FogDistances {
    let night = 1.0 - day;
    let fog = weather.fog_data;

    FogDistances::new(
        fog.day_near * day + fog.night_near * night,
        fog.day_far * day + fog.night_far * night,
        fog.day_power * day + fog.night_power * night,
    )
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
