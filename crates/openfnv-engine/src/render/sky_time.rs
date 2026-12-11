//! Climate day boundaries and time-of-day palette selection.

use openfnv_formats::esm::WeatherTime;

/// Extra colour-extension time before sunrise and after sunset, in hours.
const DAYTIME_EXTENSION: f32 = 0.5;

/// Solar noon used between the day and high-noon slots.
const NOON: f32 = 12.0;

/// Latest hour the sunset blend may reach.
const LAST_HOUR: f32 = 23.99;

/// One climate's sunrise and sunset boundaries, in hours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct SkyTiming {
    /// Sunrise begin.
    sunrise_begin: f32,

    /// Sunrise end.
    sunrise_end: f32,

    /// Sunset begin.
    sunset_begin: f32,

    /// Sunset end.
    sunset_end: f32,
}

impl Default for SkyTiming {
    fn default() -> Self {
        Self {
            sunrise_begin: 6.0,
            sunrise_end: 8.0,
            sunset_begin: 18.0,
            sunset_end: 20.0,
        }
    }
}

impl SkyTiming {
    /// Builds a timing from climate hours.
    pub(super) const fn new(
        sunrise_begin: f32,
        sunrise_end: f32,
        sunset_begin: f32,
        sunset_end: f32,
    ) -> Self {
        Self {
            sunrise_begin,
            sunrise_end,
            sunset_begin,
            sunset_end,
        }
    }

    /// Returns the extended sunrise/sunset bounds in hours.
    fn bounds(&self) -> (f32, f32, f32, f32) {
        (
            (self.sunrise_begin - DAYTIME_EXTENSION).max(0.0),
            self.sunrise_end,
            self.sunset_begin,
            (self.sunset_end + DAYTIME_EXTENSION).min(LAST_HOUR),
        )
    }

    /// Returns the two adjacent slots and the first slot's weight.
    pub(super) fn color_blend(&self, hour: f32) -> (WeatherTime, WeatherTime, f32) {
        let (sunrise_begin, sunrise_end, sunset_begin, sunset_end) = self.bounds();

        if hour > sunrise_begin && hour < sunrise_end {
            let half = (sunrise_end - sunrise_begin) * 0.5;
            let middle = sunrise_begin + half;

            if hour < middle {
                let weight = 1.0 - (middle - hour) / half;

                return (WeatherTime::Sunrise, WeatherTime::Night, weight);
            }

            let weight = 1.0 - (hour - middle) / half;

            return (WeatherTime::Sunrise, WeatherTime::Day, weight);
        }

        if hour >= sunrise_end && hour <= NOON {
            let span = NOON - sunrise_end;
            let weight = 1.0 - (NOON - hour) / span;

            return (WeatherTime::HighNoon, WeatherTime::Day, weight);
        }

        if hour > NOON && hour <= sunset_begin {
            let span = sunset_begin - NOON;
            let weight = 1.0 - (sunset_begin - hour) / span;

            return (WeatherTime::Day, WeatherTime::HighNoon, weight);
        }

        if hour > sunset_begin && hour < sunset_end {
            let half = (sunset_end - sunset_begin) * 0.5;
            let middle = sunset_begin + half;

            if hour < middle {
                let weight = 1.0 - (middle - hour) / half;

                return (WeatherTime::Sunset, WeatherTime::Day, weight);
            }

            let weight = 1.0 - (hour - middle) / half;

            return (WeatherTime::Sunset, WeatherTime::Night, weight);
        }

        (WeatherTime::Night, WeatherTime::Night, 1.0)
    }

    /// Returns the fog day factor in `0..=1`.
    pub(super) fn day_factor(&self, hour: f32) -> f32 {
        let (sunrise_begin, sunrise_end, sunset_begin, sunset_end) = self.bounds();

        if hour > sunrise_begin && hour < sunrise_end {
            return (hour - sunrise_begin) / (sunrise_end - sunrise_begin);
        }

        if hour >= sunrise_end && hour <= sunset_begin {
            return 1.0;
        }

        if hour > sunset_begin && hour < sunset_end {
            return (sunset_end - hour) / (sunset_end - sunset_begin);
        }

        0.0
    }
}

/// Picks the weather colour slot nearest an hour.
pub(super) fn time_of_day(hour: f32) -> WeatherTime {
    match hour {
        h if h < 5.0 => WeatherTime::Night,
        h if h < 7.0 => WeatherTime::Sunrise,
        h if h < 11.0 => WeatherTime::Day,
        h if h < 13.0 => WeatherTime::HighNoon,
        h if h < 17.0 => WeatherTime::Day,
        h if h < 19.5 => WeatherTime::Sunset,
        _ => WeatherTime::Night,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dawn_blends_night_into_day() {
        let timing = SkyTiming::default();

        let (first, second, weight) = timing.color_blend(5.6);
        assert_eq!(first, WeatherTime::Sunrise);
        assert_eq!(second, WeatherTime::Night);
        assert!(weight > 0.0 && weight < 0.2);

        let (first, second, weight) = timing.color_blend(7.0);
        assert_eq!(first, WeatherTime::Sunrise);
        assert_eq!(second, WeatherTime::Day);
        assert!((weight - 0.8).abs() < 0.01);
    }

    #[test]
    fn fog_reaches_full_day_at_sunrise_end() {
        let timing = SkyTiming::default();

        assert_eq!(timing.day_factor(8.0), 1.0);
        assert_eq!(timing.day_factor(12.0), 1.0);
        assert!((timing.day_factor(7.0) - 0.6).abs() < 0.01);
        assert_eq!(timing.day_factor(22.0), 0.0);
    }
}
