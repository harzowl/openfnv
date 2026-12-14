//! Climate weather selection.

use openfnv_data::{Climate, ClimateWeather, GameSetting, Global, RecordKind, Weather};

use crate::World;

use super::{add, id};

#[test]
fn selects_the_first_weather_with_positive_weight() {
    let mut world = World::new();
    let climate = add(&mut world, 0x800, RecordKind::Climate);
    let night = add(&mut world, 0x801, RecordKind::Weather);
    let clear = add(&mut world, 0x802, RecordKind::Weather);
    let zero = add(&mut world, 0x803, RecordKind::Global);
    world
        .set_weather(
            night,
            Weather {
                editor_id: Some("Night".to_string()),
                ..Weather::default()
            },
        )
        .expect("night");
    world
        .set_weather(
            clear,
            Weather {
                editor_id: Some("Clear".to_string()),
                ..Weather::default()
            },
        )
        .expect("clear");
    world
        .set_global(
            zero,
            Global {
                editor_id: Some("VNight".to_string()),
                value: 0.0,
            },
        )
        .expect("global");
    world
        .set_climate(
            climate,
            Climate {
                editor_id: Some("Default".to_string()),
                weathers: vec![
                    ClimateWeather {
                        weather: id(0x801),
                        chance: 100,
                        global: Some(id(0x803)),
                    },
                    ClimateWeather {
                        weather: id(0x802),
                        chance: 100,
                        global: None,
                    },
                ],
                ..Climate::default()
            },
        )
        .expect("climate");

    let selected = world.active_weather(climate).expect("weather");

    assert_eq!(selected.editor_id.as_deref(), Some("Clear"));
}

#[test]
fn finds_a_float_game_setting_by_editor_id() {
    let mut world = World::new();
    let setting = add(&mut world, 0x804, RecordKind::GameSetting);
    world
        .set_game_setting(
            setting,
            GameSetting {
                editor_id: Some("fSunXExtreme".to_string()),
                data: 800.0f32.to_le_bytes().to_vec(),
            },
        )
        .expect("setting");

    assert_eq!(world.game_setting_float("fSunXExtreme"), Some(800.0));
    assert_eq!(world.game_setting_float("fMissing"), None);
}

#[test]
fn finds_an_integer_game_setting_by_editor_id() {
    let mut world = World::new();
    let setting = add(&mut world, 0x805, RecordKind::GameSetting);
    world
        .set_game_setting(
            setting,
            GameSetting {
                editor_id: Some("iActivatePickLength".to_string()),
                data: 150i32.to_le_bytes().to_vec(),
            },
        )
        .expect("setting");

    assert_eq!(world.game_setting_int("iActivatePickLength"), Some(150));
    assert_eq!(world.game_setting_int("iMissing"), None);
}
