//! Session script scheduling and scripted activator integration tests.

use openfnv_core::FormId;
use openfnv_data::{
    CellGrid, Climate, ClimateWeather, Global, Quest, RecordKind, Reference as ReferenceData,
    Rotation, Script, ScriptHeader, ScriptReference, Static, Transform, Vector3, Weather,
    Worldspace,
};
use openfnv_test_support::script::{condition, line};
use openfnv_world::{CellHandle, World};

use super::add_landscape_cell;
use crate::{Input, Session};

fn number(value: f64) -> Vec<u8> {
    let mut out = vec![b'z'];
    out.extend_from_slice(&value.to_le_bytes());
    out
}

fn ref_arg(index: u16) -> Vec<u8> {
    let mut out = vec![b'r'];
    out.extend_from_slice(&index.to_le_bytes());
    out
}

fn move_to_line() -> Vec<u8> {
    let mut data = Vec::new();
    data.extend_from_slice(&4u16.to_le_bytes());
    data.extend_from_slice(&ref_arg(2));
    data.extend_from_slice(&number(0.0));
    data.extend_from_slice(&number(0.0));
    data.extend_from_slice(b"G");
    data.extend_from_slice(&3u16.to_le_bytes());
    line(Some(1), 0x109e, &data)
}

fn weather_script() -> Script {
    let mut expr = vec![b' ', b'X', 0x3e, 0x10, 0, 0];
    expr.extend_from_slice(b" 1 ==");

    let mut body = line(None, 0x16, &condition(2, &expr));
    body.extend_from_slice(&move_to_line());
    body.extend_from_slice(&line(Some(1), 0x1021, &0u16.to_le_bytes()));
    body.extend_from_slice(&line(None, 0x17, &1i16.to_le_bytes()));
    body.extend_from_slice(&line(Some(1), 0x1022, &0u16.to_le_bytes()));
    body.extend_from_slice(&line(None, 0x19, &[]));
    body.extend_from_slice(&line(None, 0x11, &[]));

    let mut begin = Vec::new();
    begin.extend_from_slice(&0i16.to_le_bytes());
    begin.extend_from_slice(&(body.len() as u32).to_le_bytes());

    let mut bytecode = line(None, 0x1d, &[]);
    bytecode.extend_from_slice(&line(None, 0x10, &begin));
    bytecode.extend_from_slice(&body);

    let header = ScriptHeader {
        is_quest: true,
        is_compiled: true,
        data_size: bytecode.len() as u32,
        ..ScriptHeader::default()
    };

    Script {
        editor_id: Some("TestRainScript".to_string()),
        header,
        source: None,
        bytecode,
        variables: Vec::new(),
        references: vec![
            ScriptReference::Form {
                form: FormId::from_raw(0x0804),
            },
            ScriptReference::Form {
                form: FormId::from_raw(0x0014),
            },
            ScriptReference::Form {
                form: FormId::from_raw(0x0805),
            },
        ],
    }
}

fn weather(name: &str) -> Weather {
    let mut data = [0u8; 15];
    data[6] = 128;
    data[7] = 128;
    data[11] = 0x04;

    Weather {
        editor_id: Some(name.to_string()),
        weather_data: data,
        ..Weather::default()
    }
}

fn add_weather_forms(world: &mut World) {
    let space = world
        .add_form(FormId::from_raw(0x0800), RecordKind::Worldspace, 0)
        .expect("worldspace");
    let climate_id = FormId::from_raw(0x0801);
    let climate = world
        .add_form(climate_id, RecordKind::Climate, 0)
        .expect("climate");
    let wet = world
        .add_form(FormId::from_raw(0x0802), RecordKind::Weather, 0)
        .expect("weather");
    let dry = world
        .add_form(FormId::from_raw(0x0803), RecordKind::Weather, 0)
        .expect("dry weather");

    world.set_weather(wet, weather("Wet")).expect("wet");

    let mut clear = weather("Dry");
    clear.weather_data[11] = 0;
    world.set_weather(dry, clear).expect("dry");

    let climate_data = Climate {
        weathers: vec![ClimateWeather {
            weather: FormId::from_raw(0x0802),
            chance: 100,
            global: None,
        }],
        ..Climate::default()
    };
    let worldspace_data = Worldspace {
        climate: Some(climate_id),
        ..Worldspace::default()
    };

    world.set_climate(climate, climate_data).expect("climate");
    world
        .set_worldspace(space, worldspace_data)
        .expect("worldspace");
    add_landscape_cell(world, 0x0900, CellGrid { x: 0, y: 0 }, Some(space));
}

fn add_script_global(world: &mut World) {
    let global = world
        .add_form(FormId::from_raw(0x0805), RecordKind::Global, 0)
        .expect("global");
    world
        .set_global(
            global,
            Global {
                editor_id: Some("Height".to_string()),
                value: 5.0,
            },
        )
        .expect("global data");
}

fn add_rain_reference(world: &mut World, cell: CellHandle) {
    let base = world
        .add_form(FormId::from_raw(0x0809), RecordKind::Activator, 0)
        .expect("activator form");
    world
        .set_static(
            base,
            Static {
                editor_id: Some("TestRain".to_string()),
                model: Some("test\\rain.nif".to_string()),
            },
        )
        .expect("activator");

    let reference_form = world
        .add_form(FormId::from_raw(0x0804), RecordKind::Reference, 0)
        .expect("reference form");
    world
        .place_reference(
            reference_form,
            base,
            cell,
            ReferenceData {
                editor_id: Some("TestRainRef".to_string()),
                base: FormId::from_raw(0x0809),
                transform: Transform::new(Vector3::new(100.0, 200.0, 300.0), Rotation::ZERO),
                scale: 1.0,
                initially_disabled: true,
                enable_parent: None,
                teleport: None,
            },
        )
        .expect("reference");
}

fn add_rain_script(world: &mut World) {
    let script = world
        .add_form(FormId::from_raw(0x0806), RecordKind::Script, 0)
        .expect("script form");
    world.set_script(script, weather_script()).expect("script");

    let quest = world
        .add_form(FormId::from_raw(0x0807), RecordKind::Quest, 0)
        .expect("quest form");
    world
        .set_quest(
            quest,
            Quest {
                editor_id: Some("TestRainQuest".to_string()),
                script: Some(FormId::from_raw(0x0806)),
                flags: 0x01,
                priority: 50,
                script_delay: 0.1,
                ..Quest::default()
            },
        )
        .expect("quest");
}

fn script_world() -> (World, FormId) {
    let mut world = World::new();

    add_weather_forms(&mut world);

    let cell_form = world.cell_by_id(FormId::from_raw(0x0900)).expect("cell");
    add_script_global(&mut world);
    add_rain_reference(&mut world, cell_form);
    add_rain_script(&mut world);

    (world, FormId::from_raw(0x0900))
}

fn active_model_names(session: &Session) -> Vec<String> {
    session
        .active_weather_activators()
        .into_iter()
        .map(|item| item.model.to_ascii_lowercase())
        .collect()
}

#[test]
fn session_runs_quest_script_and_exposes_enabled_activator() {
    let (world, cell_id) = script_world();
    let cell = world.cell_by_id(cell_id).expect("cell");
    let spawn_z = world.entry_spawn(cell).expect("spawn").transform.position.z;
    let mut session = Session::new(world, cell_id, 0).expect("session");

    session.step(Input::default(), 0.016);

    let active = session.active_weather_activators();
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].model, "test\\rain.nif");

    let pose = session.pose().expect("pose");
    let feet_z = pose.transform.position.z - pose.center_height;
    assert!((active[0].transform.position.z - (feet_z + 5.0)).abs() < 1e-3);
    assert!((active[0].transform.position.x - pose.transform.position.x).abs() < 1e-3);
    assert!((feet_z - spawn_z).abs() < 20.0);

    let dry = FormId::from_raw(0x0803);
    assert!(session.force_weather(dry, true));

    for _ in 0..8 {
        session.step(Input::default(), 0.05);
    }

    assert!(session.active_weather_activators().is_empty());
}

#[test]
fn session_runs_honest_hearts_rain_script_when_available() {
    let Some(base_path) = openfnv_test_support::game_data_file("FalloutNV.esm") else {
        return;
    };
    let Some(dlc_path) = openfnv_test_support::game_data_file("HonestHearts.esm") else {
        return;
    };

    let set = openfnv_formats_esm::PluginSet::open([base_path, dlc_path]).expect("plugin set");
    let mut world = World::default();
    openfnv_loader::Loader::load_set(&set, &mut world).expect("load set");

    let cell = FormId::from_raw(0x000d_aebb);
    let mut session = Session::new(world, cell, 0).expect("session");
    let rain = FormId::from_raw(0x0101_0c78);
    assert!(session.force_weather(rain, true));
    session.step(Input::default(), 0.016);

    let names = active_model_names(&session);
    assert!(
        names.iter().any(|name| name.ends_with("nvdlc02rain.nif")),
        "{names:?}"
    );
    assert!(
        names.iter().any(|name| name.ends_with("nvdlc02rain2.nif")),
        "{names:?}"
    );

    session.step(
        Input {
            look: Rotation::new(60f32.to_radians(), 0.0, 0.0),
            ..Input::default()
        },
        0.05,
    );

    for _ in 0..3 {
        session.step(Input::default(), 0.05);
    }

    let names = active_model_names(&session);
    assert!(
        names.iter().any(|name| name.ends_with("nvdlc02rainup.nif")),
        "{names:?}"
    );
    assert!(
        names
            .iter()
            .any(|name| name.ends_with("nvdlc02rainup2.nif")),
        "{names:?}"
    );
}
