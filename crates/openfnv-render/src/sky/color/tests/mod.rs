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
