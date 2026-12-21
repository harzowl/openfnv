//! Group lookup and retail loading tests.

use openfnv_core::{FormId, PluginId};
use openfnv_data::{ClimateWeather, RecordKind};
use openfnv_formats_esm::{Group, GroupKind, GroupLabel, PluginSet};
use openfnv_world::World;

use crate::LoadStats;
use crate::loader::group;

mod deferred;
mod deferred_spawn;
mod items;
mod plugin_bytes;

fn id(raw: u32) -> FormId {
    FormId::from_raw(raw)
}

fn group(kind: GroupKind, form_id: FormId, parent: Option<usize>) -> Group {
    Group {
        kind,
        label: GroupLabel::FormId { form_id },
        offset: 0,
        size: 24,
        depth: 0,
        parent,
    }
}

#[test]
fn finds_the_nearest_cell_label() {
    let groups = [
        group(GroupKind::TopLevel, id(0x800), None),
        group(GroupKind::CellChildren, id(0x900), Some(0)),
        group(GroupKind::CellTemporaryChildren, id(0x900), Some(1)),
    ];

    assert_eq!(group::cell(&groups, Some(2)), Some(id(0x900)));
    assert_eq!(group::cell(&groups, Some(1)), Some(id(0x900)));
    assert_eq!(group::cell(&groups, None), None);
}

#[test]
fn finds_the_enclosing_worldspace_label() {
    let groups = [
        group(GroupKind::TopLevel, id(0x800), None),
        group(GroupKind::WorldChildren, id(0x801), Some(0)),
        group(GroupKind::ExteriorCellBlock, id(0x802), Some(1)),
    ];

    assert_eq!(group::worldspace(&groups, Some(2)), Some(id(0x801)));
    assert_eq!(group::worldspace(&groups, Some(0)), None);
}

fn load_set(names: &[&str]) -> Option<(World, LoadStats)> {
    let mut paths = Vec::new();

    for name in names {
        paths.push(openfnv_test_support::game_data_file(name)?);
    }

    let set = PluginSet::open(paths).expect("open plugin set");
    let mut world = World::new();
    let stats = LoadStats::load_set(&set, &mut world).expect("load plugin set");

    Some((world, stats))
}

fn assert_live_reference(world: &World) {
    let reference = world.references().next().expect("reference").reference;

    assert!(world.form_data(reference.base()).is_some());
    assert!(world.cell(reference.cell()).is_some());
}

#[test]
fn loads_an_add_on_set() {
    let Some((world, stats)) = load_set(&["FalloutNV.esm", "DeadMoney.esm"]) else {
        return;
    };

    assert!(stats.references > 0);
    assert!(
        world
            .forms()
            .any(|entry| entry.form.id().plugin_id() == PluginId::from_raw(1))
    );

    assert_live_reference(&world);
}

#[test]
fn loads_the_base_plugin() {
    let Some((world, stats)) = load_set(&["FalloutNV.esm"]) else {
        return;
    };

    assert!(stats.references > 0);
    assert!(!world.cells().next().is_none());
    assert!(!world.references().next().is_none());

    let static_form = world
        .forms()
        .find(|entry| entry.form.kind() == RecordKind::Static)
        .map(|entry| entry.handle)
        .expect("static");
    let static_data = world.static_data(static_form).expect("static data");

    assert!(static_data.model.is_some());

    let cell = world.cell_by_id(id(0x000d_aebb)).expect("Goodsprings");
    let landscape = world.landscape(cell).expect("Goodsprings landscape");
    let heights = landscape.heights.as_ref().expect("heights");

    assert_eq!(heights.height(0, 0), Some(8344.0));
    assert_eq!(landscape.base_layers.len(), 4);

    let texture = landscape.base_layers[0].texture;
    let texture_form = world.form(texture).expect("landscape texture");
    let texture_data = world.land_texture(texture_form).expect("ltex");
    let set_form = world
        .form(texture_data.texture_set.expect("texture set"))
        .expect("texture set form");
    let set = world.texture_set(set_form).expect("txst");

    assert_eq!(
        set.diffuse.as_deref(),
        Some("Landscape\\RockCanyonRubbleDirt01.dds")
    );
    assert!(stats.landscapes > 0);
    assert_eq!(stats.skipped_landscapes, 1);

    let spawn = world.entry_spawn(cell).expect("entry spawn");
    assert!((spawn.transform.position.x + 73_162.93).abs() < 0.1);
    assert!((spawn.transform.position.y - 1312.4348).abs() < 0.1);
    assert!((spawn.transform.position.z - 8688.841).abs() < 0.1);
    assert!((spawn.transform.rotation.yaw - 1.270_798_4).abs() < 1e-4);
    assert_eq!(spawn.transform.rotation.pitch, 0.0);
    assert_eq!(spawn.transform.rotation.roll, 0.0);
    assert_eq!(world.game_setting_float("fSunXExtreme"), Some(800.0));
    assert_eq!(world.game_setting_float("fSunYExtreme"), Some(-100.0));
    assert_eq!(world.game_setting_float("fSunZExtreme"), Some(-100.0));
    assert_live_reference(&world);
}

#[test]
fn loads_placed_actor_and_creature_references() {
    let Some((world, _)) = load_set(&["FalloutNV.esm"]) else {
        return;
    };

    for kind in [RecordKind::ActorReference, RecordKind::CreatureReference] {
        assert!(world.references().any(|entry| {
            world
                .form_data(entry.reference.form())
                .is_some_and(|data| data.kind() == kind)
        }));
    }
}

#[test]
fn resolves_reference_enable_parents() {
    let Some((world, _)) = load_set(&["FalloutNV.esm"]) else {
        return;
    };
    let child_form = world.form(id(0x0014_ea61)).expect("child form");
    let child = world
        .reference_by_form(child_form)
        .and_then(|handle| world.reference(handle))
        .expect("child reference");
    let parent = child.data().enable_parent.expect("enable parent");

    assert_eq!(parent.parent, id(0x0014_ea5d));
    assert!(!parent.opposite);
    assert!(
        world
            .form(parent.parent)
            .and_then(|form| world.reference_by_form(form))
            .is_some()
    );
}

#[test]
fn loads_static_collections_with_parts() {
    let Some((world, _)) = load_set(&["FalloutNV.esm"]) else {
        return;
    };

    let collection = world
        .forms()
        .filter_map(|entry| world.static_collection_data(entry.handle))
        .find(|collection| !collection.parts.is_empty())
        .expect("static collection");

    assert!(
        collection
            .parts
            .iter()
            .any(|part| !part.placements.is_empty())
    );

    let part = collection
        .parts
        .iter()
        .find(|part| !part.placements.is_empty())
        .expect("placement");
    let part_form = world.form(part.base).expect("part form");

    assert!(world.static_data(part_form).is_some());
}

fn weather_name<'a>(world: &'a World, entry: &ClimateWeather) -> Option<&'a str> {
    world
        .form(entry.weather)
        .and_then(|form| world.weather_data(form))
        .and_then(|weather| weather.editor_id.as_deref())
}

#[test]
fn resolves_the_goodsprings_region() {
    let Some((world, _)) = load_set(&["FalloutNV.esm"]) else {
        return;
    };
    let space = world.form(id(0x000d_a726)).expect("WastelandNV");
    let cell = world.cell_by_id(id(0x000d_aebb)).expect("Goodsprings");
    let spawn = world.entry_spawn(cell).expect("Goodsprings spawn");
    let region = world
        .cell_region_at(cell, space, spawn.transform.position)
        .expect("region");

    assert_eq!(region.editor_id.as_deref(), Some("GSWeatherRegion"));
    assert_eq!(region.weathers.len(), 1);
    assert_eq!(
        weather_name(&world, &region.weathers[0]),
        Some("NVWastelandGS")
    );
}

/// Asserts the decoded clear-weather colours for WastelandNV.
fn assert_wasteland_weather(world: &openfnv_world::World, climate_form: openfnv_world::FormHandle) {
    let clear = world.active_weather(climate_form).expect("active weather");
    assert_eq!(clear.editor_id.as_deref(), Some("NVWastelandClear"));
    assert_eq!(
        (
            clear.sky_upper.day.red,
            clear.sky_upper.day.green,
            clear.sky_upper.day.blue,
            clear.sky_upper.day.alpha
        ),
        (50, 71, 135, 0)
    );
    assert_eq!(
        (
            clear.ambient.day.red,
            clear.ambient.day.green,
            clear.ambient.day.blue,
            clear.ambient.day.alpha
        ),
        (87, 105, 138, 0)
    );
    assert_eq!(
        (
            clear.sunlight.day.red,
            clear.sunlight.day.green,
            clear.sunlight.day.blue,
            clear.sunlight.day.alpha
        ),
        (255, 227, 170, 0)
    );
    assert_eq!(
        (
            clear.sky_lower.day.red,
            clear.sky_lower.day.green,
            clear.sky_lower.day.blue,
            clear.sky_lower.day.alpha
        ),
        (92, 115, 148, 0)
    );
    assert_eq!(
        (
            clear.horizon.day.red,
            clear.horizon.day.green,
            clear.horizon.day.blue,
            clear.horizon.day.alpha
        ),
        (221, 233, 236, 0)
    );
    assert_eq!(
        (
            clear.fog.day.red,
            clear.fog.day.green,
            clear.fog.day.blue,
            clear.fog.day.alpha
        ),
        (150, 168, 190, 0)
    );
}

#[test]
fn resolves_the_wasteland_weather() {
    let Some((world, _)) = load_set(&["FalloutNV.esm"]) else {
        return;
    };
    let worldspace = world
        .form(id(0x000d_a726))
        .and_then(|form| world.worldspace_data(form))
        .expect("WastelandNV");
    let climate_form = world
        .form(worldspace.climate.expect("climate"))
        .expect("climate form");
    let climate = world.climate_data(climate_form).expect("climate");

    assert_eq!(climate.editor_id.as_deref(), Some("NVDefaultClimate"));
    assert_eq!(climate.stars_model.as_deref(), Some("Sky\\Stars.nif"));

    let timing = climate.timing.expect("timing");
    assert_eq!(
        (
            timing.sunrise_begin,
            timing.sunrise_end,
            timing.sunset_begin,
            timing.sunset_end,
        ),
        (36, 48, 108, 120)
    );

    let night = climate
        .weathers
        .iter()
        .find(|entry| weather_name(&world, entry) == Some("NVWastelandClearNight"))
        .expect("night weather");
    let night_global = world
        .form(night.global.expect("night global"))
        .and_then(|form| world.global_data(form))
        .expect("global");
    assert_eq!(night_global.value, 0.0);

    assert_wasteland_weather(&world, climate_form);
}

#[test]
fn resolves_goodsprings_weather_image_space_modifiers() {
    let Some((world, _)) = load_set(&["FalloutNV.esm"]) else {
        return;
    };
    let weather_form = world
        .forms()
        .filter(|entry| entry.form.kind() == RecordKind::Weather)
        .find(|entry| {
            world
                .weather_data(entry.handle)
                .and_then(|weather| weather.editor_id.as_deref())
                == Some("NVWastelandGS")
        })
        .map(|entry| entry.handle)
        .expect("NVWastelandGS");
    let weather = world.weather_data(weather_form).expect("weather");
    assert!(weather.precipitation_model.is_none());
    assert_eq!(
        weather.image_space_parameters.first.first.eye_adapt_speed,
        1.0
    );

    let name_for = |slot: Option<openfnv_core::FormId>| {
        slot.and_then(|id| world.form(id))
            .and_then(|form| world.image_space_modifier_data(form))
            .and_then(|modifier| modifier.editor_id.as_deref())
    };
    let modifiers = weather.image_space_modifiers;
    let names = [
        name_for(modifiers.sunrise),
        name_for(modifiers.day),
        name_for(modifiers.sunset),
        name_for(modifiers.night),
        name_for(modifiers.high_noon),
        name_for(modifiers.midnight),
    ];

    assert_eq!(
        names,
        [
            Some("NVWastelandSunriseIS"),
            Some("NVWastelandIS"),
            Some("NVWastelandSunsetIS"),
            Some("NVWastelandNightIS"),
            Some("NVWastelandIS"),
            None,
        ]
    );
}

#[test]
fn resolves_goodsprings_base_image_space() {
    let Some((world, _)) = load_set(&["FalloutNV.esm"]) else {
        return;
    };
    let cell = world.cell_by_id(id(0x000d_aebb)).expect("Goodsprings");
    let image_space = world.usable_image_space(cell).expect("image space");

    assert_eq!(image_space.editor_id.as_deref(), Some("NVDefaultExterior"));
    assert_eq!(image_space.parameters.shader_constants, 15);
    assert!((image_space.parameters.color_and_alpha.brightness - 1.0).abs() < 1e-6);
    assert!((image_space.parameters.color_and_alpha.contrast_pivot - 0.2).abs() < 1e-6);
}

#[test]
fn loads_script_quest_and_activator_from_addon() {
    let (Some(base), Some(addon)) = (
        openfnv_test_support::game_data_file("FalloutNV.esm"),
        openfnv_test_support::game_data_file("HonestHearts.esm"),
    ) else {
        return;
    };
    let set = PluginSet::open([base, addon]).expect("open add-on set");
    let mut world = World::new();
    LoadStats::load_set(&set, &mut world).expect("load add-on set");

    let script_form = world.form(id(0x0100_ede5)).expect("rain script form");
    let script = world.script_data(script_form).expect("rain script");
    assert_eq!(script.editor_id.as_deref(), Some("NVDLC02rainscript"));
    assert!(script.header.is_quest);
    assert!(!script.bytecode.is_empty());
    assert_eq!(script.variables.len(), 9);
    assert_eq!(script.references.len(), 12);
    assert!(matches!(
        script.references[0],
        openfnv_data::ScriptReference::Form { .. }
    ));

    let quest_form = world.form(id(0x0100_ede7)).expect("rain quest form");
    let quest = world.quest_data(quest_form).expect("rain quest");
    assert_eq!(quest.script, Some(id(0x0100_ede5)));
    assert!(quest.is_start_game_enabled());
    assert!((quest.script_delay - 0.1).abs() < 1e-6);

    let activator_form = world.form(id(0x0100_ede6)).expect("rain activator");
    let activator = world.static_data(activator_form).expect("activator model");
    assert_eq!(
        activator.model.as_deref(),
        Some("NVDLC02\\sky\\NVDLC02Rain.nif")
    );
}
