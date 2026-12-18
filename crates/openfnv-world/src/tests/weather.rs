//! Climate weather selection.

use openfnv_core::Position;
use openfnv_data::{Climate, ClimateWeather, GameSetting, Global, RecordKind, Weather};

use crate::{FormHandle, World};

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
                ..Global::default()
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

pub(super) fn named_weather(world: &mut World, raw: u32, name: &str) -> FormHandle {
    let form = add(world, raw, RecordKind::Weather);
    let value = Weather {
        editor_id: Some(name.to_owned()),
        ..Weather::default()
    };
    world.set_weather(form, value).expect("weather");

    form
}

pub(super) fn region_weather_world() -> (World, FormHandle, FormHandle) {
    let mut world = World::new();
    let space = add(&mut world, 0x7ff, RecordKind::Worldspace);
    world
        .set_worldspace(
            space,
            openfnv_data::Worldspace {
                climate: Some(id(0x800)),
                ..openfnv_data::Worldspace::default()
            },
        )
        .expect("worldspace");

    let climate = add(&mut world, 0x800, RecordKind::Climate);
    let region = add(&mut world, 0x803, RecordKind::Region);
    let entry = |weather| openfnv_data::ClimateWeather {
        weather,
        chance: 100,
        global: None,
    };

    for (raw, name) in [(0x801, "Climate"), (0x802, "Region")] {
        named_weather(&mut world, raw, name);
    }

    world
        .set_climate(
            climate,
            Climate {
                weathers: vec![entry(id(0x801))],
                ..Climate::default()
            },
        )
        .expect("climate");
    world
        .set_region(
            region,
            openfnv_data::Region {
                worldspace: Some(id(0x7ff)),
                shapes: vec![openfnv_data::RegionShape {
                    edge_falloff: 0,
                    points: vec![
                        openfnv_data::RegionPoint { x: 0.0, y: 0.0 },
                        openfnv_data::RegionPoint { x: 10.0, y: 0.0 },
                        openfnv_data::RegionPoint { x: 10.0, y: 10.0 },
                        openfnv_data::RegionPoint { x: 0.0, y: 10.0 },
                    ],
                }],
                weathers: vec![entry(id(0x802))],
                ..openfnv_data::Region::default()
            },
        )
        .expect("region");

    (world, space, climate)
}

#[test]
fn region_weather_overrides_the_climate() {
    let (world, space, climate) = region_weather_world();
    let inside = world
        .weather_at(climate, space, Position::new(5.0, 5.0, 0.0))
        .expect("inside");
    assert_eq!(inside.editor_id.as_deref(), Some("Region"));

    let outside = world
        .weather_at(climate, space, Position::new(20.0, 5.0, 0.0))
        .expect("outside");
    assert_eq!(outside.editor_id.as_deref(), Some("Climate"));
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
fn assigns_typed_game_setting_values_and_reports_missing_settings() {
    use crate::GameSettingChange;
    use openfnv_data::GameSettingValue;

    let mut world = World::new();
    let float = add(&mut world, 0x806, RecordKind::GameSetting);
    world
        .set_game_setting(
            float,
            GameSetting {
                editor_id: Some("fTestSpeed".to_string()),
                data: 1.0f32.to_le_bytes().to_vec(),
            },
        )
        .expect("float");

    let text = add(&mut world, 0x807, RecordKind::GameSetting);
    world
        .set_game_setting(
            text,
            GameSetting {
                editor_id: Some("sTestText".to_string()),
                data: b"before\0".to_vec(),
            },
        )
        .expect("string");

    assert_eq!(
        world.assign_game_setting("ftestspeed", "2.5"),
        GameSettingChange::Updated {
            editor_id: "fTestSpeed".to_string(),
            value: GameSettingValue::Float { value: 2.5 }
        }
    );
    assert_eq!(world.game_setting_float("fTestSpeed"), Some(2.5));
    assert_eq!(
        world.game_setting_value("fTestSpeed"),
        Some(GameSettingValue::Float { value: 2.5 })
    );
    assert_eq!(
        world.assign_game_setting("sTestText", "after"),
        GameSettingChange::Updated {
            editor_id: "sTestText".to_string(),
            value: GameSettingValue::String {
                value: "after".to_string()
            }
        }
    );
    assert_eq!(
        world.game_setting_value("sTestText"),
        Some(GameSettingValue::String {
            value: "after".to_string()
        })
    );
    assert_eq!(
        world.assign_game_setting("fMissing", "1"),
        GameSettingChange::NotFound
    );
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

#[test]
fn weighted_selection_follows_chance_and_global_weights() {
    let mut world = World::new();
    let first = add(&mut world, 0x810, RecordKind::Weather);
    let second = add(&mut world, 0x811, RecordKind::Weather);
    let chance_global = add(&mut world, 0x812, RecordKind::Global);
    world
        .set_global(
            chance_global,
            Global {
                editor_id: Some("Chance".to_string()),
                value: 300.0,
                ..Global::default()
            },
        )
        .expect("global");

    let entries = [
        ClimateWeather {
            weather: id(0x810),
            chance: 100,
            global: None,
        },
        ClimateWeather {
            weather: id(0x811),
            chance: 1,
            global: Some(id(0x812)),
        },
    ];

    assert_eq!(world.weighted_weather(&entries, 0), Some(first));
    assert_eq!(world.weighted_weather(&entries, 99), Some(first));
    assert_eq!(world.weighted_weather(&entries, 100), Some(second));
    assert_eq!(world.weighted_weather(&entries, 399), Some(second));
    assert_eq!(world.weighted_weather(&entries, 400), Some(first));
}
