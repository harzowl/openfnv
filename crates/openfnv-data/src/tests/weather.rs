//! Weather, climate and game-global decoding tests.

use openfnv_core::{FormId, Rgb, Rgba};

use crate::{ByteRgba, WeatherSlot};
use openfnv_core::Seconds;

use super::fields;
use super::list::weather_list;
use crate::{
    Cell, Climate, ClimateWeather, CloudLayerSpeeds, GameSetting, Global, GlobalKind, Weather,
};

fn channels(color: ByteRgba) -> [u8; 4] {
    [color.red, color.green, color.blue, color.alpha]
}

fn assert_decoded_weather(weather: &Weather) {
    assert_eq!(channels(weather.sky.sky_upper.day), [10, 20, 30, 0]);
    assert_eq!(channels(weather.sky.ambient.day), [7, 8, 9, 0]);
    assert_eq!(channels(weather.sky.sunlight.day), [11, 12, 13, 0]);
    assert_eq!(channels(weather.sky.sky_lower.day), [4, 5, 6, 0]);
    assert_eq!(channels(weather.sky.horizon.day), [1, 2, 3, 0]);
    assert_eq!(channels(weather.sky.clouds_lower.day), [5, 6, 7, 0]);
    assert_eq!(channels(weather.sky.clouds_upper.day), [41, 42, 43, 0]);
    assert_eq!(weather.cloud_layer_count.value(), 4);
    assert_eq!(
        weather.cloud_layer_speeds,
        CloudLayerSpeeds {
            first_layer: 52,
            second_layer: 0,
            third_layer: 0,
            fourth_layer: 65,
        }
    );
    assert_eq!(
        weather.cloud_textures.first_layer.as_deref(),
        Some("Sky\\alpha.dds")
    );
    assert_eq!(
        weather.cloud_textures.fourth_layer.as_deref(),
        Some("Sky\\NVCloudlight.dds")
    );
    assert_eq!(
        channels(weather.cloud_colors.first_layer.day),
        [21, 22, 23, 0]
    );
    assert_eq!(
        channels(weather.cloud_colors.fourth_layer.high_noon),
        [31, 32, 33, 0]
    );
    assert_eq!(weather.packed.wind_speed(), 50);
    assert_eq!(weather.packed.transition_spread(), 255);
    assert_eq!(weather.packed.sun_glare(), 54);
    assert_eq!(weather.packed.flags(), 1);
    assert_eq!(weather.packed.lightning_color(), Rgb::new(0.0, 0.0, 0.0));
}

#[test]
fn decodes_weather_colours_and_cloud_layers() {
    let mut colors = vec![0u8; 10 * 24];
    colors[4..8].copy_from_slice(&[10, 20, 30, 0]);
    colors[2 * 24 + 4..2 * 24 + 8].copy_from_slice(&[5, 6, 7, 0]);
    colors[3 * 24 + 4..3 * 24 + 8].copy_from_slice(&[7, 8, 9, 0]);
    colors[4 * 24 + 4..4 * 24 + 8].copy_from_slice(&[11, 12, 13, 0]);
    colors[7 * 24 + 4..7 * 24 + 8].copy_from_slice(&[4, 5, 6, 0]);
    colors[8 * 24 + 4..8 * 24 + 8].copy_from_slice(&[1, 2, 3, 0]);
    colors[9 * 24 + 4..9 * 24 + 8].copy_from_slice(&[41, 42, 43, 0]);

    let mut cloud_colors = vec![0u8; 96];
    cloud_colors[4..8].copy_from_slice(&[21, 22, 23, 0]);
    cloud_colors[88..92].copy_from_slice(&[31, 32, 33, 0]);

    let weather = Weather::decode(fields([
        (b"EDID", b"NVWastelandClear\0"),
        (b"NAM0", &colors),
        (b"DNAM", b"Sky\\alpha.dds\0"),
        (b"CNAM", b"Sky\\alpha.dds\0"),
        (b"ANAM", b"Sky\\alpha.dds\0"),
        (b"BNAM", b"Sky\\NVCloudlight.dds\0"),
        (b"ONAM", &[52, 0, 0, 65]),
        (b"PNAM", &cloud_colors),
        (b"LNAM", &4u32.to_le_bytes()),
        (
            b"DATA",
            &[50, 45, 45, 255, 54, 0, 0, 0, 0, 0, 255, 1, 0, 0, 0],
        ),
    ]))
    .expect("weather");

    assert_decoded_weather(&weather);
    assert_eq!(weather.fog_data, crate::WeatherFog::default());
}

#[test]
fn decodes_weather_hdr_parameters() {
    let mut hdr = Vec::new();
    let values: [f32; 14] = std::array::from_fn(|index| index as f32 * 0.5 - 1.25);

    for value in values {
        hdr.extend_from_slice(&value.to_le_bytes());
    }

    let weather = Weather::decode(fields([(b"HNAM", &hdr)])).expect("weather");

    assert_eq!(weather.hdr_data, values);
    assert!(Weather::decode(fields([(b"HNAM", &hdr[..52])])).is_err());
}

#[test]
fn decodes_weather_fog_distances_and_powers() {
    let mut fog = Vec::new();

    for value in [100.0f32, 200.0, 300.0, 400.0, 1.5, 2.5] {
        fog.extend_from_slice(&value.to_le_bytes());
    }

    let weather = Weather::decode(fields([(b"FNAM", &fog)])).expect("weather");

    assert_eq!(weather.fog_data.day_near, 100.0);
    assert_eq!(weather.fog_data.day_far, 200.0);
    assert_eq!(weather.fog_data.night_near, 300.0);
    assert_eq!(weather.fog_data.night_far, 400.0);
    assert_eq!(weather.fog_data.day_power, 1.5);
    assert_eq!(weather.fog_data.night_power, 2.5);

    let old = Weather::decode(fields([(b"FNAM", &fog[..16])])).expect("old fog");
    assert_eq!(old.fog_data.day_near, 100.0);
    assert_eq!(old.fog_data.night_far, 400.0);
    assert_eq!(old.fog_data.day_power, 1.0);
    assert_eq!(old.fog_data.night_power, 1.0);
}

#[test]
fn widens_the_older_four_slot_weather_colours() {
    let mut old = vec![0u8; 10 * 16];
    old[4..8].copy_from_slice(&[40, 50, 60, 0]);

    let old = Weather::decode(fields([(b"NAM0", &old)])).expect("old weather");

    assert_eq!(channels(old.sky.sky_upper.day), [40, 50, 60, 0]);
    assert_eq!(old.sky.sky_upper.high_noon, ByteRgba::default());
}

#[test]
fn decodes_climate_weathers_timing_and_textures() {
    let mut list = Vec::new();
    list.extend_from_slice(&0x800u32.to_le_bytes());
    list.extend_from_slice(&100u32.to_le_bytes());
    list.extend_from_slice(&0x801u32.to_le_bytes());

    let climate = Climate::decode(fields([
        (b"EDID", b"NVWasteland\0"),
        (b"WLST", &list),
        (b"TNAM", &[36, 48, 108, 120, 0, 131]),
        (b"FNAM", b"Sky\\Sun.dds\0"),
        (b"GNAM", b"Sky\\NV_sunglare.dds\0"),
        (b"MODL", b"Sky\\Stars.nif\0"),
    ]))
    .expect("climate");

    assert_eq!(
        climate.weathers,
        [ClimateWeather {
            weather: FormId::from_raw(0x800),
            fallback: crate::ClimateChance { chance: 100 },
            global: Some(FormId::from_raw(0x801)),
        }]
    );
    assert_eq!(climate.timing.expect("timing").sunset_end, 120);
    assert_eq!(climate.sun_textures.disc.as_deref(), Some("Sky\\Sun.dds"));
    assert_eq!(
        climate.sun_textures.glare.as_deref(),
        Some("Sky\\NV_sunglare.dds")
    );
    assert_eq!(climate.stars_model.as_deref(), Some("Sky\\Stars.nif"));
}

#[test]
fn decodes_a_game_global() {
    let global = Global::decode(fields([
        (b"EDID", b"VNig\0"),
        (b"FNAM", b"f"),
        (b"FLTV", &0.0f32.to_le_bytes()),
    ]))
    .expect("global");

    assert_eq!(global.editor_id.as_deref(), Some("VNig"));
    assert_eq!(global.kind, GlobalKind::Float);
    assert_eq!(global.value, 0.0);
}

#[test]
fn decodes_global_kinds_and_formats_listing_text() {
    for (marker, kind) in [(b's', GlobalKind::Short), (b'l', GlobalKind::Long)] {
        let global = Global::decode(fields([(b"FNAM", &[marker])])).expect("global");
        assert_eq!(global.kind, kind);
    }

    let short = GlobalKind::from_marker(b's');
    let long = GlobalKind::from_marker(b'l');
    let float = GlobalKind::from_marker(b'f');

    assert_eq!(short.display_text(-12.9).as_deref(), Some("-12"));
    assert_eq!(long.display_text(1234.7).as_deref(), Some("1234"));
    assert_eq!(float.display_text(2.5).as_deref(), Some("2.5000"));
    assert_eq!(GlobalKind::from_marker(b'?'), GlobalKind::Other);
    assert_eq!(GlobalKind::Other.display_text(1.0), None);
}

#[test]
fn decodes_a_game_setting_float() {
    let setting = GameSetting::decode(fields([
        (b"EDID", b"fSunXExtreme\0"),
        (b"DATA", &800.0f32.to_le_bytes()),
    ]))
    .expect("game setting");

    assert_eq!(setting.editor_id.as_deref(), Some("fSunXExtreme"));
    assert_eq!(setting.float(), Some(800.0));
}

#[test]
fn decodes_an_integer_game_setting() {
    let setting = GameSetting::decode(fields([
        (b"EDID", b"iActivatePickLength\0"),
        (b"DATA", &150i32.to_le_bytes()),
    ]))
    .expect("game setting");

    assert_eq!(setting.editor_id.as_deref(), Some("iActivatePickLength"));
    assert_eq!(setting.int(), Some(150));
}

fn typed_game_settings() -> (GameSetting, GameSetting, GameSetting) {
    let float = GameSetting::decode(fields([
        (b"EDID", b"fSunXExtreme\0"),
        (b"DATA", &800.0f32.to_le_bytes()),
    ]))
    .expect("float setting");
    let int = GameSetting::decode(fields([
        (b"EDID", b"iActivatePickLength\0"),
        (b"DATA", &150i32.to_le_bytes()),
    ]))
    .expect("int setting");
    let text = GameSetting::decode(fields([(b"EDID", b"sTestText\0"), (b"DATA", b"hello\0")]))
        .expect("string setting");

    (float, int, text)
}

#[test]
fn classifies_and_reads_typed_game_setting_values() {
    use crate::{GameSettingKind, GameSettingValue};

    let (float, int, text) = typed_game_settings();

    assert_eq!(float.kind(), Some(GameSettingKind::Float));
    assert_eq!(int.kind(), Some(GameSettingKind::Int));
    assert_eq!(text.kind(), Some(GameSettingKind::String));
    assert_eq!(
        float.value(),
        Some(GameSettingValue::Float { value: 800.0 })
    );
    assert_eq!(text.string().as_deref(), Some("hello"));
}

#[test]
fn assigns_text_and_formats_typed_game_setting_values() {
    use crate::GameSettingValue;

    let (mut float, mut int, mut text) = typed_game_settings();

    assert_eq!(
        float.assign_text("123.5"),
        Some(GameSettingValue::Float { value: 123.5 })
    );
    assert_eq!(float.float(), Some(123.5));
    assert_eq!(
        int.assign_text("77"),
        Some(GameSettingValue::Int { value: 77 })
    );
    assert_eq!(int.int(), Some(77));
    assert_eq!(
        text.assign_text("updated"),
        Some(GameSettingValue::String {
            value: "updated".to_string()
        })
    );
    assert_eq!(text.string().as_deref(), Some("updated"));
    assert_eq!(GameSettingValue::Bool { value: true }.display_text(), "1");
    assert_eq!(
        GameSettingValue::Float { value: 1.5 }.display_text(),
        "1.50"
    );
    assert_eq!(
        GameSettingValue::String {
            value: "x".to_string()
        }
        .display_text(),
        "x"
    );
}

#[test]
fn decodes_weather_image_space_slots() {
    let weather = Weather::decode(fields([
        (b"\0IAD", &0x800u32.to_le_bytes()),
        (b"\x01IAD", &0x801u32.to_le_bytes()),
        (b"\x02IAD", &0x802u32.to_le_bytes()),
        (b"\x03IAD", &0x803u32.to_le_bytes()),
        (b"\x04IAD", &0x804u32.to_le_bytes()),
        (b"MNAM", &0x805u32.to_le_bytes()),
    ]))
    .expect("weather");

    let modifiers = weather.image_space_modifiers;
    assert_eq!(
        modifiers.get(WeatherSlot::Sunrise).map(FormId::raw),
        Some(0x800)
    );
    assert_eq!(
        modifiers.get(WeatherSlot::Day).map(FormId::raw),
        Some(0x805)
    );
    assert_eq!(
        modifiers.get(WeatherSlot::Sunset).map(FormId::raw),
        Some(0x802)
    );
    assert_eq!(
        modifiers.get(WeatherSlot::Night).map(FormId::raw),
        Some(0x803)
    );
    assert_eq!(
        modifiers.get(WeatherSlot::HighNoon).map(FormId::raw),
        Some(0x804)
    );
    assert_eq!(modifiers.get(WeatherSlot::Midnight), None);
}

#[test]
fn decodes_image_space_modifier_colour_keys() {
    let mut data = vec![0u8; 244];
    data[4..8].copy_from_slice(&2.0f32.to_le_bytes());

    let mut keys = Vec::new();

    for (time, red, green, blue, alpha) in
        [(0.0f32, 1.0, 0.5, 0.25, 0.5), (1.0, 1.0, 1.0, 1.0, 0.0)]
    {
        for value in [time, red, green, blue, alpha] {
            keys.extend_from_slice(&value.to_le_bytes());
        }
    }

    let modifier = crate::ImageSpaceModifier::decode(fields([
        (b"EDID", b"WeatherIS\0"),
        (b"DNAM", &data),
        (b"TNAM", &keys),
        (b"NAM3", &keys),
    ]))
    .expect("modifier");

    assert_eq!(modifier.editor_id.as_deref(), Some("WeatherIS"));
    assert_eq!(modifier.duration, 2.0);
    assert!(!modifier.override_time);
    assert_eq!(
        modifier.tint_at(Seconds::new(0.0)),
        Rgba::new(1.0, 0.5, 0.25, 0.5)
    );

    let middle = modifier.tint_at(Seconds::new(0.5));
    assert!((middle.green - 0.75).abs() < 1e-6);
    assert!((middle.alpha - 0.25).abs() < 1e-6);
    assert_eq!(
        modifier.fade_at(Seconds::new(2.0)),
        Rgba::transparent_white()
    );
}

#[test]
fn decodes_weather_legacy_data_model_inam_and_sounds() {
    let mut inam = Vec::new();
    inam.extend_from_slice(&[0u8; 152]);
    inam.extend_from_slice(&[0u8; 152]);
    inam[0..4].copy_from_slice(&1.25f32.to_le_bytes());
    inam[152..156].copy_from_slice(&2.5f32.to_le_bytes());

    let mut sounds = Vec::new();
    sounds.extend_from_slice(&0x800u32.to_le_bytes());
    sounds.extend_from_slice(&3u32.to_le_bytes());

    let weather = Weather::decode(fields([
        (b"DATA", &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]),
        (b"MODL", b"Meshes\\Precip.nif\0"),
        (b"INAM", &inam),
        (b"SNAM", &sounds),
    ]))
    .expect("weather");

    assert_eq!(weather.packed.wind_speed(), 1);
    assert_eq!(weather.packed.transition_spread(), 4);
    assert_eq!(weather.packed.sun_glare(), 5);
    assert_eq!(weather.packed.precipitation_begin(), 7);
    assert_eq!(weather.packed.precipitation_end(), 8);
    assert_eq!(weather.packed.flags(), 12);
    assert_eq!(weather.packed.lightning_color(), Rgb::new(1.0, 1.0, 1.0));
    assert_eq!(
        weather.identity.precipitation_model.as_deref(),
        Some("Meshes\\Precip.nif")
    );
    assert_eq!(
        weather.image_space_parameters.first.first.eye_adapt_speed,
        1.25
    );
    assert_eq!(
        weather.image_space_parameters.second.first.eye_adapt_speed,
        2.5
    );
    assert_eq!(weather.sounds.len(), 1);
    assert_eq!(weather.sounds[0].sound.raw(), 0x800);
    assert_eq!(weather.sounds[0].kind, 3);
    assert!(Weather::decode(fields([(b"INAM", &inam[..300])])).is_err());
}

#[test]
fn weather_lists_prepend_sort_and_replace() {
    let first = weather_list(&[(0x810, 10), (0x811, 50), (0x812, 10)]);
    let replacement = weather_list(&[(0x813, 20)]);

    let climate = Climate::decode(fields([
        (b"WLST", first.as_slice()),
        (b"WLST", &[]),
        (b"WLST", replacement.as_slice()),
    ]))
    .expect("climate");

    assert_eq!(climate.weathers.len(), 1);
    assert_eq!(climate.weathers[0].weather.raw(), 0x813);
    assert_eq!(climate.weathers[0].chance, 20);

    let climate = Climate::decode(fields([(b"WLST", &first)])).expect("climate");
    let order: Vec<_> = climate
        .weathers
        .iter()
        .map(|entry| entry.weather.raw())
        .collect();

    assert_eq!(order, [0x811, 0x812, 0x810]);
}

#[test]
fn decodes_interior_cell_climate() {
    let climate = 0x000d_b00du32.to_le_bytes();
    let flags = [0x80u8];
    let cell = Cell::decode(fields([(b"DATA", &flags), (b"XCCM", &climate)])).expect("cell");

    assert_eq!(cell.named.flags, 0x80);
    assert_eq!(cell.climate, Some(FormId::from_raw(0x000d_b00d)));
}
