use super::*;

fn weather(data6: u8, data7: u8) -> Weather {
    let mut weather_data = openfnv_data::WeatherData::default();

    weather_data
        .set_precipitation_thresholds(openfnv_data::PrecipitationThresholds::new(data6, data7));

    Weather {
        packed: weather_data,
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
