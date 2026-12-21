//! Weather sky colour, timing and cloud layer unit tests.

use openfnv_core::{Rgb, Rgba};
use openfnv_data::{ByteRgba, CloudLayerCount, CloudLayerSpeeds, Weather, WeatherData};

use crate::sky::atmosphere::color::{CloudLayer, WeatherBlend, cloud_color_at};
use crate::sky::celestial::sun::Timing;
use crate::sky::*;
use openfnv_data::WeatherSlot;

fn weather_with_wind(wind: u8) -> Weather {
    let mut weather_data = WeatherData::default();

    weather_data.set_wind_speed(wind);

    Weather {
        cloud_layer_count: CloudLayerCount::new(3),
        cloud_layer_speeds: CloudLayerSpeeds {
            first_layer: 255,
            second_layer: 128,
            third_layer: 0,
            fourth_layer: 255,
        },
        packed: weather_data,
        ..Weather::default()
    }
}

fn channels(color: ByteRgba) -> (u8, u8, u8, u8) {
    (color.red, color.green, color.blue, color.alpha)
}

#[test]
fn neutral_colours_are_normalized() {
    let sky = Sky::neutral();

    assert!(sky.upper.blue > sky.upper.red);
    assert!(sky.horizon.red > sky.upper.red);
    assert!(sky.lower.red < sky.horizon.red);
}

#[test]
fn dawn_blends_night_into_day() {
    let timing = Timing {
        sunrise_begin: 6.0,
        sunrise_end: 8.0,
        sunset_begin: 18.0,
        sunset_end: 20.0,
    };

    let blend = timing.blend(5.6);

    assert_eq!(
        (blend.first, blend.second),
        (WeatherSlot::Sunrise, WeatherSlot::Night)
    );
    assert!(
        blend.weight.value() > 0.0 && blend.weight.value() < 0.2,
        "{}",
        blend.weight.value()
    );

    let blend = timing.blend(7.0);

    assert_eq!(
        (blend.first, blend.second),
        (WeatherSlot::Sunrise, WeatherSlot::Day)
    );
    assert!(
        (blend.weight.value() - 0.8).abs() < 0.01,
        "{}",
        blend.weight.value()
    );
}

#[test]
fn day_and_night_slots_follow_noon_and_sunset() {
    let timing = Timing {
        sunrise_begin: 6.0,
        sunrise_end: 8.0,
        sunset_begin: 18.0,
        sunset_end: 20.0,
    };

    assert_eq!(
        timing.blend(12.0),
        WeatherBlend::new(WeatherSlot::HighNoon, WeatherSlot::Day, 1.0)
    );
    assert_eq!(
        timing.blend(15.0),
        WeatherBlend::new(WeatherSlot::Day, WeatherSlot::HighNoon, 0.5)
    );

    let blend = timing.blend(18.5);

    assert_eq!(
        (blend.first, blend.second),
        (WeatherSlot::Sunset, WeatherSlot::Day)
    );
    assert!(
        (blend.weight.value() - 0.4).abs() < 0.01,
        "{}",
        blend.weight.value()
    );

    assert_eq!(
        timing.blend(22.0),
        WeatherBlend::new(WeatherSlot::Night, WeatherSlot::Night, 1.0)
    );
}

#[test]
fn atmosphere_masks_select_weather_colours() {
    let sky = Sky {
        upper: Rgb::new(0.1, 0.2, 0.3),
        horizon: Rgb::new(0.4, 0.5, 0.6),
        lower: Rgb::new(0.7, 0.8, 0.9),
        fog: Rgb::new(0.0, 0.0, 0.0),
        ambient: Rgb::new(0.0, 0.0, 0.0),
        sunlight: Rgb::new(0.0, 0.0, 0.0),
        stars: Rgb::new(0.0, 0.0, 0.0),
    };

    assert_eq!(
        sky.dome_color(Rgba::new(1.0, 0.0, 0.0, 0.5)),
        Rgba::new(0.4, 0.5, 0.6, 0.5)
    );
    assert_eq!(
        sky.dome_color(Rgba::new(0.0, 1.0, 0.0, 0.75)),
        Rgba::new(0.7, 0.8, 0.9, 0.75)
    );
    assert_eq!(
        sky.dome_color(Rgba::new(0.0, 0.0, 1.0, 1.0)),
        Rgba::new(0.1, 0.2, 0.3, 1.0)
    );

    let mixed = sky.dome_color(Rgba::new(0.25, 0.25, 0.5, 1.0));

    assert!((mixed.red - 0.325).abs() < 1e-6, "{mixed:?}");
    assert!((mixed.green - 0.425).abs() < 1e-6, "{mixed:?}");
    assert!((mixed.blue - 0.525).abs() < 1e-6, "{mixed:?}");
}

#[test]
fn cloud_layers_wrap_and_scale_with_wind() {
    let mut weather = weather_with_wind(255);
    weather.cloud_colors.first_layer.day = ByteRgba {
        red: 255,
        green: 0,
        blue: 0,
        alpha: 0,
    };
    weather.cloud_colors.fourth_layer.day = ByteRgba {
        red: 0,
        green: 255,
        blue: 0,
        alpha: 0,
    };
    weather.cloud_textures.fourth_layer = Some("sky\\lower.dds".to_string());

    let day = WeatherBlend::new(WeatherSlot::Day, WeatherSlot::Day, 1.0);
    let first = CloudLayer::from_weather(&weather, None, 1.0, 0, day);
    let third = CloudLayer::from_weather(&weather, None, 1.0, 3, day);

    assert_eq!(first.color, Rgb::new(1.0, 0.0, 0.0));
    assert!((first.speed.turns_per_second() - 0.1).abs() < 1e-6);
    assert_eq!(third.color, Rgb::new(1.0, 0.0, 0.0));
    assert!((third.speed.turns_per_second() - 0.1).abs() < 1e-6);
    assert_eq!(third.texture.as_deref(), Some("sky\\lower.dds"));

    let mut half_weather_data = WeatherData::default();

    half_weather_data.set_wind_speed(128);

    let half_wind = Weather {
        packed: half_weather_data,
        ..weather
    };
    let slow = CloudLayer::from_weather(&half_wind, None, 1.0, 1, day);

    assert!((slow.speed.turns_per_second() - 0.1 * 128.0 / 255.0 * 128.0 / 255.0).abs() < 1e-6);
}

#[test]
fn weather_colours_stay_normalized_bytes() {
    let value = ByteRgba {
        red: 255,
        green: 128,
        blue: 0,
        alpha: 0,
    };
    let rgb = color(value);

    assert!((rgb.red - 1.0).abs() < 1e-6);
    assert!((rgb.green - 128.0 / 255.0).abs() < 1e-6);
    assert!(rgb.blue.abs() < 1e-6);
}

#[test]
fn zero_layer_weathers_use_built_in_cloud_colors() {
    let weather = Weather {
        cloud_layer_count: CloudLayerCount::new(0),
        ..Weather::default()
    };

    assert_eq!(
        channels(cloud_color_at(&weather, 2, WeatherSlot::Sunrise)),
        (70, 75, 91, 0)
    );
    assert_eq!(
        channels(cloud_color_at(&weather, 2, WeatherSlot::Day)),
        (155, 155, 155, 0)
    );
    assert_eq!(
        channels(cloud_color_at(&weather, 2, WeatherSlot::Sunset)),
        (83, 89, 108, 0)
    );
    assert_eq!(
        channels(cloud_color_at(&weather, 2, WeatherSlot::Night)),
        (15, 20, 28, 0)
    );
    assert_eq!(
        channels(cloud_color_at(&weather, 2, WeatherSlot::HighNoon)),
        (83, 89, 108, 0)
    );
}

#[test]
fn zero_cloud_slots_take_the_other_weathers_color() {
    let mut current = weather_with_wind(255);
    let mut previous = current.clone();
    previous.cloud_colors.first_layer.day = ByteRgba {
        red: 0,
        green: 0,
        blue: 255,
        alpha: 0,
    };
    current.cloud_colors.first_layer.day = ByteRgba::default();

    let day = WeatherBlend::new(WeatherSlot::Day, WeatherSlot::Day, 1.0);
    let from_previous = CloudLayer::from_weather(&current, Some(&previous), 0.25, 0, day);
    assert_eq!(from_previous.color, Rgb::new(0.0, 0.0, 1.0));
    assert_eq!(from_previous.texture_blend, Some(0.25));

    previous.cloud_colors.first_layer.day = ByteRgba::default();
    current.cloud_colors.first_layer.day = ByteRgba {
        red: 255,
        green: 0,
        blue: 0,
        alpha: 0,
    };

    let from_current = CloudLayer::from_weather(&current, Some(&previous), 0.25, 0, day);
    assert_eq!(from_current.color, Rgb::new(1.0, 0.0, 0.0));
}
