//! Weather sky colour, timing and cloud layer unit tests.

use crate::sky::color::{DAY, HIGH_NOON, NIGHT, SUNRISE, SUNSET, cloud_color_at, cloud_layer};
use crate::sky::sun::Timing;
use crate::sky::*;
use openfnv_data::{Weather, WeatherColor};

#[test]
fn neutral_colours_are_normalized() {
    let sky = Sky::neutral();

    assert!(sky.upper[2] > sky.upper[0]);
    assert!(sky.horizon[0] > sky.upper[0]);
    assert!(sky.lower[0] < sky.horizon[0]);
}

#[test]
fn dawn_blends_night_into_day() {
    let timing = Timing {
        sunrise_begin: 6.0,
        sunrise_end: 8.0,
        sunset_begin: 18.0,
        sunset_end: 20.0,
    };

    let (first, second, weight) = timing.blend(5.6);

    assert_eq!((first, second), (SUNRISE, NIGHT));
    assert!(weight > 0.0 && weight < 0.2, "{weight}");

    let (first, second, weight) = timing.blend(7.0);

    assert_eq!((first, second), (SUNRISE, DAY));
    assert!((weight - 0.8).abs() < 0.01, "{weight}");
}

#[test]
fn day_and_night_slots_follow_noon_and_sunset() {
    let timing = Timing {
        sunrise_begin: 6.0,
        sunrise_end: 8.0,
        sunset_begin: 18.0,
        sunset_end: 20.0,
    };

    assert_eq!(timing.blend(12.0), (HIGH_NOON, DAY, 1.0));
    assert_eq!(timing.blend(15.0), (DAY, HIGH_NOON, 0.5));

    let (first, second, weight) = timing.blend(18.5);

    assert_eq!((first, second), (SUNSET, DAY));
    assert!((weight - 0.4).abs() < 0.01, "{weight}");

    assert_eq!(timing.blend(22.0), (NIGHT, NIGHT, 1.0));
}

#[test]
fn atmosphere_masks_select_weather_colours() {
    let sky = Sky {
        upper: [0.1, 0.2, 0.3],
        horizon: [0.4, 0.5, 0.6],
        lower: [0.7, 0.8, 0.9],
        fog: [0.0; 3],
        ambient: [0.0; 3],
        sunlight: [0.0; 3],
        stars: [0.0; 3],
    };

    assert_eq!(sky.dome_color([1.0, 0.0, 0.0, 0.5]), [0.4, 0.5, 0.6, 0.5]);
    assert_eq!(sky.dome_color([0.0, 1.0, 0.0, 0.75]), [0.7, 0.8, 0.9, 0.75]);
    assert_eq!(sky.dome_color([0.0, 0.0, 1.0, 1.0]), [0.1, 0.2, 0.3, 1.0]);

    let mixed = sky.dome_color([0.25, 0.25, 0.5, 1.0]);

    for (value, expected) in mixed[..3].iter().zip([0.325, 0.425, 0.525]) {
        assert!((value - expected).abs() < 1e-6, "{value}");
    }
}

#[test]
fn cloud_layers_wrap_and_scale_with_wind() {
    let mut weather = Weather {
        cloud_layer_count: 3,
        cloud_layer_speeds: [255, 128, 0, 255],
        weather_data: [255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        ..Weather::default()
    };
    weather.cloud_colors[0].values[DAY] = WeatherColor {
        red: 255,
        green: 0,
        blue: 0,
        alpha: 0,
    };
    weather.cloud_colors[3].values[DAY] = WeatherColor {
        red: 0,
        green: 255,
        blue: 0,
        alpha: 0,
    };
    weather.cloud_textures[3] = Some("sky\\lower.dds".to_string());

    let first = cloud_layer(&weather, None, 1.0, 0, DAY, DAY, 1.0);
    let third = cloud_layer(&weather, None, 1.0, 3, DAY, DAY, 1.0);

    assert_eq!(first.color, [1.0, 0.0, 0.0]);
    assert!((first.speed - 0.1).abs() < 1e-6, "{}", first.speed);
    assert_eq!(third.color, [1.0, 0.0, 0.0]);
    assert!((third.speed - 0.1).abs() < 1e-6, "{}", third.speed);
    assert_eq!(third.texture.as_deref(), Some("sky\\lower.dds"));

    let half_wind = Weather {
        weather_data: [128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        ..weather
    };
    let slow = cloud_layer(&half_wind, None, 1.0, 1, DAY, DAY, 1.0);

    assert!((slow.speed - 0.1 * 128.0 / 255.0 * 128.0 / 255.0).abs() < 1e-6);
}

#[test]
fn weather_colours_stay_normalized_bytes() {
    let value = WeatherColor {
        red: 255,
        green: 128,
        blue: 0,
        alpha: 0,
    };

    assert!((color(value)[0] - 1.0).abs() < 1e-6);
    assert!((color(value)[1] - 128.0 / 255.0).abs() < 1e-6);
    assert!(color(value)[2].abs() < 1e-6);
}

#[test]
fn zero_layer_weathers_use_built_in_cloud_colors() {
    let weather = Weather {
        cloud_layer_count: 0,
        ..Weather::default()
    };

    assert_eq!(
        cloud_color_at(&weather, 2, SUNRISE).to_array(),
        [70, 75, 91, 0]
    );
    assert_eq!(
        cloud_color_at(&weather, 2, DAY).to_array(),
        [155, 155, 155, 0]
    );
    assert_eq!(
        cloud_color_at(&weather, 2, SUNSET).to_array(),
        [83, 89, 108, 0]
    );
    assert_eq!(
        cloud_color_at(&weather, 2, NIGHT).to_array(),
        [15, 20, 28, 0]
    );
    assert_eq!(
        cloud_color_at(&weather, 2, HIGH_NOON).to_array(),
        [83, 89, 108, 0]
    );
}

#[test]
fn zero_cloud_slots_take_the_other_weathers_color() {
    let mut current = Weather {
        cloud_layer_count: 3,
        weather_data: [255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        ..Weather::default()
    };
    let mut previous = current.clone();
    previous.cloud_colors[0].values[DAY] = WeatherColor {
        red: 0,
        green: 0,
        blue: 255,
        alpha: 0,
    };
    current.cloud_colors[0].values[DAY] = WeatherColor::default();

    let from_previous = cloud_layer(&current, Some(&previous), 0.25, 0, DAY, DAY, 1.0);
    assert_eq!(from_previous.color, [0.0, 0.0, 1.0]);
    assert_eq!(from_previous.texture_blend, Some(0.25));

    previous.cloud_colors[0].values[DAY] = WeatherColor::default();
    current.cloud_colors[0].values[DAY] = WeatherColor {
        red: 255,
        green: 0,
        blue: 0,
        alpha: 0,
    };

    let from_current = cloud_layer(&current, Some(&previous), 0.25, 0, DAY, DAY, 1.0);
    assert_eq!(from_current.color, [1.0, 0.0, 0.0]);
}
