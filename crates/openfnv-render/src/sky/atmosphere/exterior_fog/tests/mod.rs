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

fn fog_weather(near: (f32, f32), far: (f32, f32), power: (f32, f32)) -> Weather {
    Weather {
        fog_data: WeatherFog {
            day_near: near.0,
            day_far: far.0,
            night_near: near.1,
            night_far: far.1,
            day_power: power.0,
            night_power: power.1,
        },
        ..Weather::default()
    }
}

#[test]
fn weather_fog_blends_day_night_and_previous_weather() {
    let weather = fog_weather((100.0, 50.0), (1000.0, 500.0), (1.0, 3.0));
    let previous = fog_weather((200.0, 100.0), (2000.0, 1000.0), (2.0, 4.0));
    let day = ExteriorFog::resolve(
        &weather,
        None,
        1.0,
        12.0,
        timing(),
        0.5,
        Rgb::new(0.5, 0.5, 0.5),
    );
    let values = day.values();

    assert_eq!(
        (values.near(), values.far(), values.power()),
        (100.0, 1000.0, 1.0)
    );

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
    let values = mixed.values();

    assert!((values.near() - expected_near).abs() < 1e-4);

    let day_power = day_factor + 3.0 * (1.0 - day_factor);
    let previous_power = 2.0 * day_factor + 4.0 * (1.0 - day_factor);
    assert!((values.power() - (0.25 * day_power + 0.75 * previous_power)).abs() < 1e-4);
    assert_eq!(values.color(), Rgb::new(0.5, 0.5, 0.5));
}
