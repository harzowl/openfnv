//! Synthetic weather, climate, and global record tests.

use openfnv_formats::FormId;
use openfnv_formats::esm::{ClimateTiming, ClimateWeather, Record, WeatherColor, WeatherTime};

use crate::support as builder;
use crate::support::{lookup, plugin_with};

#[test]
fn parses_a_worldspace_climate() {
    let climate: u32 = 0x0015_0100;
    let data = [
        builder::sub(*b"EDID", b"TestWorld\0"),
        builder::sub(*b"CNAM", &climate.to_le_bytes()),
    ]
    .concat();
    let world = builder::record(*b"WRLD", 0, 0x0015_0000, &data);
    let plugin = plugin_with(&world);

    let Record::Worldspace { worldspace } = lookup(&plugin, 0x0015_0000) else {
        panic!("expected a WRLD record");
    };

    assert_eq!(worldspace.climate, Some(FormId::from_raw(climate)));
}

#[test]
fn parses_weather_colors_and_fog() {
    let mut colors = vec![0u8; 240];
    // NAM0 group order: sky upper, fog, unused, ambient, sunlight, sun,
    // stars, sky lower, horizon, unused. Each group has six RGBA slots.
    colors[0 * 24 + 4..0 * 24 + 8].copy_from_slice(&[50, 71, 135, 0]);
    colors[1 * 24 + 4..1 * 24 + 8].copy_from_slice(&[150, 168, 190, 0]);
    colors[8 * 24 + 4..8 * 24 + 8].copy_from_slice(&[221, 233, 236, 0]);

    let mut fog = Vec::new();

    for value in [-10.0f32, 200_000.0, 5.0, 900.0, 0.6, 0.5] {
        fog.extend_from_slice(&value.to_le_bytes());
    }

    let data = [
        builder::sub(*b"EDID", b"TestWeather\0"),
        builder::sub(*b"NAM0", &colors),
        builder::sub(*b"FNAM", &fog),
    ]
    .concat();
    let weather = builder::record(*b"WTHR", 0, 0x0016_0000, &data);
    let plugin = plugin_with(&weather);

    let Record::Weather { weather } = lookup(&plugin, 0x0016_0000) else {
        panic!("expected a WTHR record");
    };

    assert_eq!(
        weather.sky_upper.get(WeatherTime::Day),
        WeatherColor {
            red: 50,
            green: 71,
            blue: 135,
            alpha: 0
        }
    );
    assert_eq!(
        weather.horizon.get(WeatherTime::Day),
        WeatherColor {
            red: 221,
            green: 233,
            blue: 236,
            alpha: 0
        }
    );

    let fog = weather.fog_distances.expect("fog distances");
    assert_eq!(fog.day_near, -10.0);
    assert_eq!(fog.day_far, 200_000.0);
    assert_eq!(fog.night_near, 5.0);
    assert_eq!(fog.night_far, 900.0);
    assert_eq!(fog.day_power, 0.6);
    assert_eq!(fog.night_power, 0.5);
    assert_eq!(fog.near(WeatherTime::Night), 5.0);
}
