//! Weather precipitation blend thresholds and active particle counts.

use openfnv_data::Weather;

/// Scale applied to weather `DATA[6]` and `DATA[7]` before adding the bounds.
///
/// The retail update scales both bytes by `0.999`; the previous-weather
/// threshold adds `0.001` and the current-weather threshold starts at zero.
const THRESHOLD_RANGE: f32 = 0.999;

/// Floor added to the previous weather's scaled `DATA[7]` threshold.
const PREVIOUS_THRESHOLD_FLOOR: f32 = 0.001;

/// Returns the normalized weather transition share.
pub(crate) fn transition_share(percent: f32, has_previous: bool) -> f32 {
    if has_previous {
        percent.clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// Returns the current weather's lower precipitation fade threshold.
pub(crate) fn current_low_threshold(weather: &Weather) -> f32 {
    f32::from(weather.data_byte(6)) / 255.0 * THRESHOLD_RANGE
}

/// Returns the previous weather's upper precipitation fade threshold.
pub(crate) fn previous_high_threshold(weather: &Weather) -> f32 {
    f32::from(weather.data_byte(7)) / 255.0 * THRESHOLD_RANGE + PREVIOUS_THRESHOLD_FLOOR
}

/// Returns the upper threshold for an optional previous weather.
pub(crate) fn previous_high_for(weather: Option<&Weather>) -> f32 {
    weather.map_or(PREVIOUS_THRESHOLD_FLOOR, previous_high_threshold)
}

/// Returns the current root's precipitation fade factor.
///
/// The factor stays zero until the transition share passes `low`, then rises
/// linearly to one.
pub(crate) fn current_factor(share: f32, low: f32) -> f32 {
    if low < share {
        (share - low) / (1.0 - low)
    } else {
        0.0
    }
}

/// Returns the previous root's precipitation fade factor.
///
/// The factor falls from one at zero to zero at `high`.
pub(crate) fn previous_factor(share: f32, high: f32) -> f32 {
    if share < high {
        1.0 - share / high
    } else {
        0.0
    }
}

/// Returns the active particle count for one system after a fade factor.
pub(crate) fn active_particles(particle_count: u16, factor: f32) -> u16 {
    (f32::from(particle_count) * factor)
        .trunc()
        .clamp(0.0, f32::from(u16::MAX)) as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    fn weather(data6: u8, data7: u8) -> Weather {
        let mut data = [0u8; 15];
        data[6] = data6;
        data[7] = data7;

        Weather {
            weather_data: data,
            ..Weather::default()
        }
    }

    #[test]
    fn thresholds_use_data_6_and_data_7_with_the_retail_scale() {
        let dry = weather(0, 0);

        assert_eq!(current_low_threshold(&dry), 0.0);
        assert!((previous_high_threshold(&dry) - 0.001).abs() < 1e-7);

        let full = weather(255, 255);

        assert!((current_low_threshold(&full) - 0.999).abs() < 1e-6);
        assert!((previous_high_threshold(&full) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn fade_factors_follow_the_retail_ramps() {
        let low = 0.25;
        let high = 0.75;

        assert_eq!(current_factor(0.25, low), 0.0);
        assert_eq!(current_factor(0.0, low), 0.0);
        assert!((current_factor(0.625, low) - 0.5).abs() < 1e-6);
        assert!((current_factor(1.0, low) - 1.0).abs() < 1e-6);

        assert_eq!(previous_factor(0.75, high), 0.0);
        assert_eq!(previous_factor(1.0, high), 0.0);
        assert!((previous_factor(0.375, high) - 0.5).abs() < 1e-6);
        assert!((previous_factor(0.0, high) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn transition_share_is_full_without_a_previous_weather() {
        assert_eq!(transition_share(0.2, false), 1.0);
        assert_eq!(transition_share(0.2, true), 0.2);
        assert_eq!(transition_share(2.0, true), 1.0);
    }

    #[test]
    fn active_counts_truncate_and_clamp() {
        assert_eq!(active_particles(10, 0.0), 0);
        assert_eq!(active_particles(10, 0.59), 5);
        assert_eq!(active_particles(10, 1.0), 10);
        assert_eq!(active_particles(10, 2.0), 20);
        assert_eq!(active_particles(10, -1.0), 0);
    }
}
