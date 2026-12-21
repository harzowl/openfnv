//! World index maintenance and large-window stress tests.

use openfnv_data::{Cell as CellData, RecordKind, Worldspace};

use super::{add, cell_value, id, reference_value, world_with_worldspace_cell};
use crate::{FormHandle, World};

#[test]
fn cell_indexes_follow_upsert_window_changes_and_removal() {
    let (mut world, space, first) = world_with_worldspace_cell(0, 0);
    let second_form = add(&mut world, 0x901, RecordKind::Cell);
    let second = world
        .add_cell(second_form, cell_value(1, 0), Some(space))
        .expect("second cell");

    assert_eq!(world.cell_in_grid(space, 0, 0), Some(first));
    assert_eq!(world.cell_in_grid(space, 1, 0), Some(second));
    assert_eq!(world.cells_around(first, 1), [first, second]);

    let moved = world
        .upsert_cell(
            world.cell(first).expect("first").form(),
            cell_value(5, 5),
            Some(space),
        )
        .expect("upsert");
    assert_eq!(moved, first);
    assert_eq!(world.cell_in_grid(space, 0, 0), None);
    assert_eq!(world.cell_in_grid(space, 5, 5), Some(first));
    assert_eq!(world.cells_around(first, 1), [first]);

    world.remove_cell(second).expect("remove");
    assert_eq!(world.cell_in_grid(space, 1, 0), None);
    assert_eq!(world.cells_around(first, 8), [first]);
}

#[test]
fn reference_window_index_follows_position_cell_and_removal() {
    let (mut world, space, _cell) = world_with_worldspace_cell(0, 0);
    let cell = world.cell_by_id(id(0x900)).expect("cell");
    let stat = add(&mut world, 0x801, RecordKind::Static);
    let form = add(&mut world, 0xa00, RecordKind::Reference);
    let handle = world
        .place_reference(form, stat, cell, reference_value(id(0x801)))
        .expect("reference");
    let mut data = reference_value(id(0x801));
    data.transform.position.x = 20.0;
    data.transform.position.y = 20.0;
    world
        .place_reference(form, stat, cell, data.clone())
        .expect("replace inside");

    assert_eq!(world.references_in_window(cell, 0), [handle]);

    data.transform.position.x = 20_000.0;
    world
        .place_reference(form, stat, cell, data.clone())
        .expect("replace outside");
    assert!(world.references_in_window(cell, 0).is_empty());

    data.transform.position.x = 30.0;
    world
        .place_reference(form, stat, cell, data)
        .expect("replace inside again");
    assert_eq!(world.references_in_window(cell, 0), [handle]);

    let interior_form = add(&mut world, 0x902, RecordKind::Cell);
    let interior = world
        .add_cell(interior_form, CellData::default(), None)
        .expect("interior");
    world.move_reference(handle, interior).expect("move");
    assert!(world.references_in_window(cell, 0).is_empty());
    assert_eq!(world.references_in_window(interior, 0), [handle]);

    world.remove_reference(handle).expect("remove");
    assert!(world.references_in_window(interior, 0).is_empty());
    assert_eq!(world.cell_in_grid(space, 0, 0), Some(cell));
}

fn set_named_global(world: &mut World, global: FormHandle, name: &str, value: f32) {
    world
        .set_global(
            global,
            openfnv_data::Global {
                data: openfnv_data::GlobalData {
                    editor_id: Some(name.to_string()),
                    value,
                },
                ..openfnv_data::Global::default()
            },
        )
        .expect("global");
}

fn add_named_global(world: &mut World, name: &str, value: f32) -> FormHandle {
    let global = add(world, 0x810, RecordKind::Global);
    set_named_global(world, global, name, value);

    global
}

#[test]
fn editor_id_indexes_follow_updates_and_keep_case_insensitive_weather() {
    let mut world = World::new();
    let global = add_named_global(&mut world, "GameHour", 10.0);

    assert_eq!(
        world
            .global_by_editor_id("GameHour")
            .map(|value| value.value),
        Some(10.0)
    );

    set_named_global(&mut world, global, "Renamed", 12.0);
    assert!(world.global_by_editor_id("GameHour").is_none());
    assert_eq!(
        world
            .global_by_editor_id("Renamed")
            .map(|value| value.value),
        Some(12.0)
    );

    let weather = add(&mut world, 0x820, RecordKind::Weather);
    world
        .set_weather(
            weather,
            openfnv_data::Weather {
                identity: openfnv_data::WeatherIdentity {
                    editor_id: Some("Clear".to_string()),
                    ..openfnv_data::WeatherIdentity::default()
                },
                ..openfnv_data::Weather::default()
            },
        )
        .expect("weather");
    assert_eq!(world.weather_by_editor_id("clear"), Some(id(0x820)));
    assert_eq!(world.weather_by_editor_id("missing"), None);
}

#[test]
fn global_records_keep_first_insertion_order_across_updates() {
    let mut world = World::new();
    let first = add(&mut world, 0x810, RecordKind::Global);
    let second = add(&mut world, 0x811, RecordKind::Global);

    for (form, name, value) in [(second, "Second", 2.0), (first, "First", 1.0)] {
        set_named_global(&mut world, form, name, value);
    }

    world
        .set_global(
            first,
            openfnv_data::Global {
                data: openfnv_data::GlobalData {
                    editor_id: Some("FirstRenamed".to_string()),
                    value: 3.0,
                },
                ..openfnv_data::Global::default()
            },
        )
        .expect("update");

    let names: Vec<&str> = world
        .global_records()
        .filter_map(|entry| entry.global.editor_id.as_deref())
        .collect();
    assert_eq!(names, ["Second", "FirstRenamed"]);
}

#[test]
fn large_windows_and_spatial_reference_buckets_keep_arena_order() {
    let mut world = World::new();
    let space = add(&mut world, 0x800, RecordKind::Worldspace);
    world
        .set_worldspace(space, Worldspace::default())
        .expect("worldspace");

    let mut center = None;
    let mut raw = 0x1000u32;

    for x in -20..=20 {
        for y in -20..=20 {
            let form = add(&mut world, raw, RecordKind::Cell);
            raw += 1;

            let cell = world
                .add_cell(form, cell_value(x, y), Some(space))
                .expect("cell");

            if x == 0 && y == 0 {
                center = Some(cell);
            }
        }
    }

    let center = center.expect("center cell");
    let stat = add(&mut world, 0x801, RecordKind::Static);
    let mut expected = Vec::new();

    for index in 0..2000u32 {
        let form = add(&mut world, 0x2000 + index, RecordKind::Reference);
        let mut value = reference_value(id(0x801));
        let grid_x = (index % 50) as i32 - 25;
        let grid_y = (index / 50) as i32 - 20;
        value.transform.position.x = grid_x as f32 * 4096.0 + 100.0;
        value.transform.position.y = grid_y as f32 * 4096.0 + 100.0;

        let handle = world
            .place_reference(form, stat, center, value)
            .expect("reference");

        if (-2..=2).contains(&grid_x) && (-2..=2).contains(&grid_y) {
            expected.push(handle);
        }
    }

    assert_eq!(world.cells_around(center, 20).len(), 41 * 41);
    assert_eq!(world.references_in_window(center, 2), expected);
}
