use super::*;
use openfnv_core::Rgb;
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

    let day = ExteriorFog::resolve(
        &weather,
        None,
        1.0,
        12.0,
        timing(),
        0.5,
        Rgb::new(0.5, 0.5, 0.5),
    );
    assert_eq!((day.near, day.far, day.power), (100.0, 1000.0, 1.0));

    let mixed = ExteriorFog::resolve(
        &weather,
        Some(&previous),
        0.25,
        19.0,
        timing(),
        0.5,
        Rgb::new(0.5, 0.5, 0.5),
    );
    let day_factor = day_factor(19.0, timing(), 0.5);
    let expected_near = 0.25 * (100.0 * day_factor + 50.0 * (1.0 - day_factor))
        + 0.75 * (200.0 * day_factor + 100.0 * (1.0 - day_factor));
    assert!((mixed.near - expected_near).abs() < 1e-4);

    let day_power = 1.0 * day_factor + 3.0 * (1.0 - day_factor);
    let previous_power = 2.0 * day_factor + 4.0 * (1.0 - day_factor);
    assert!((mixed.power - (0.25 * day_power + 0.75 * previous_power)).abs() < 1e-4);
    assert_eq!(mixed.color, Rgb::new(0.5, 0.5, 0.5));
}
