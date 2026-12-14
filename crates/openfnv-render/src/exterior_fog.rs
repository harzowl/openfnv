//! Exterior weather distance fog from the weather `FNAM` table.

use openfnv_data::Weather;

use crate::interior::InteriorFog;
use crate::sun::Timing;

/// Generic distance-fog inputs written into the camera fog uniform.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FogValues {
    /// Fog colour in normalized RGB.
    pub color: [f32; 3],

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
    pub color: [f32; 3],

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
        color: [f32; 3],
    ) -> Self {
        let day = day_factor(hour, timing, extension);
        let current = sample(weather, day);
        let (near, far, power) = previous.map_or(current, |previous| {
            let previous = sample(previous, day);
            (
                current.0 * percent + previous.0 * (1.0 - percent),
                current.1 * percent + previous.1 * (1.0 - percent),
                current.2 * percent + previous.2 * (1.0 - percent),
            )
        });

        Self {
            color,
            near,
            far,
            power,
        }
    }
}

/// Returns day-factor fog values for one weather.
fn sample(weather: &Weather, day: f32) -> (f32, f32, f32) {
    let night = 1.0 - day;
    let fog = weather.fog_data;

    (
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
            return (sunset_end - hour) / span;
        }
    }

    0.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use openfnv_data::{Weather, WeatherFog};

    fn timing() -> Timing {
        Timing {
            sunrise_begin: 6.0,
            sunrise_end: 8.0,
            sunset_begin: 18.0,
            sunset_end: 20.0,
        }
    }

    #[test]
    fn day_factor_spans_extended_sunrise_and_sunset() {
        let timing = timing();

        assert_eq!(day_factor(5.0, timing, 0.5), 0.0);
        assert!((day_factor(7.0, timing, 0.5) - 1.5 / 2.5).abs() < 1e-6);
        assert_eq!(day_factor(12.0, timing, 0.5), 1.0);
        assert!((day_factor(19.0, timing, 0.5) - 1.5 / 2.5).abs() < 1e-6);
        assert_eq!(day_factor(21.0, timing, 0.5), 0.0);
    }

    #[test]
    fn weather_fog_blends_day_night_and_previous_weather() {
        let weather = Weather {
            fog_data: WeatherFog {
                day_near: 100.0,
                day_far: 1000.0,
                night_near: 50.0,
                night_far: 500.0,
                day_power: 1.0,
                night_power: 3.0,
            },
            ..Weather::default()
        };
        let previous = Weather {
            fog_data: WeatherFog {
                day_near: 200.0,
                day_far: 2000.0,
                night_near: 100.0,
                night_far: 1000.0,
                day_power: 2.0,
                night_power: 4.0,
            },
            ..Weather::default()
        };

        let day = ExteriorFog::resolve(&weather, None, 1.0, 12.0, timing(), 0.5, [0.5; 3]);
        assert_eq!((day.near, day.far, day.power), (100.0, 1000.0, 1.0));

        let mixed = ExteriorFog::resolve(
            &weather,
            Some(&previous),
            0.25,
            19.0,
            timing(),
            0.5,
            [0.5; 3],
        );
        let day_factor = day_factor(19.0, timing(), 0.5);
        let expected_near = 0.25 * (100.0 * day_factor + 50.0 * (1.0 - day_factor))
            + 0.75 * (200.0 * day_factor + 100.0 * (1.0 - day_factor));
        assert!((mixed.near - expected_near).abs() < 1e-4);

        let day_power = 1.0 * day_factor + 3.0 * (1.0 - day_factor);
        let previous_power = 2.0 * day_factor + 4.0 * (1.0 - day_factor);
        assert!((mixed.power - (0.25 * day_power + 0.75 * previous_power)).abs() < 1e-4);
        assert_eq!(mixed.color, [0.5; 3]);
    }
}
