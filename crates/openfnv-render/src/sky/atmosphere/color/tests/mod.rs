use super::*;
use openfnv_core::Rgb;
use openfnv_data::{ByteRgba, WeatherSlot};

fn colors(value: u8) -> WeatherColors {
    let color = ByteRgba {
        red: value,
        green: value,
        blue: value,
        alpha: 0,
    };

    WeatherColors {
        sunrise: color,
        day: color,
        sunset: color,
        night: color,
        high_noon: color,
        midnight: color,
    }
}

#[test]
fn previous_weather_blends_by_the_transition_percent() {
    let mixed = blend_pair(
        colors(255),
        Some(colors(0)),
        WeatherBlend::new(WeatherSlot::Day, WeatherSlot::Day, 1.0),
        0.25,
    );

    assert!((mixed.red - 0.25).abs() < 1e-6, "{mixed:?}");
    assert!((mixed.green - 0.25).abs() < 1e-6);
    assert!((mixed.blue - 0.25).abs() < 1e-6);
}

#[test]
fn flash_adds_before_clamping_to_weather_limits() {
    assert_eq!(
        finish_color(Rgb::new(0.5, 0.25, 0.0), 0.25, Rgb::new(1.0, 1.0, 1.0)),
        Rgb::new(0.75, 0.5, 0.25)
    );
    assert_eq!(
        finish_color(Rgb::new(0.5, 0.25, 0.0), 0.25, Rgb::new(0.6, 0.3, 0.2)),
        Rgb::new(0.6, 0.3, 0.2)
    );
    assert_eq!(
        finish_color(Rgb::new(1.5, -0.5, 0.5), 0.0, Rgb::new(1.0, 1.0, 1.0)),
        Rgb::new(1.0, 0.0, 0.5)
    );
}
