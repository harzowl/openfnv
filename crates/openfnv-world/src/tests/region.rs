//! Region lookup by world position.

use openfnv_core::Position;
use openfnv_data::{ClimateWeather, RecordKind, Region, RegionPoint, RegionShape};

use crate::{CellHandle, FormHandle, World};

use super::{add, cell_value, id};

fn square() -> RegionShape {
    RegionShape {
        edge_falloff: 0,
        points: vec![
            RegionPoint { x: 0.0, y: 0.0 },
            RegionPoint { x: 10.0, y: 0.0 },
            RegionPoint { x: 10.0, y: 10.0 },
            RegionPoint { x: 0.0, y: 10.0 },
        ],
    }
}

fn weather_region(
    worldspace: u32,
    weather: u32,
    weather_override: bool,
    weather_priority: u8,
) -> Region {
    Region {
        editor_id: Some(format!("Region{weather:x}")),
        worldspace: Some(id(worldspace)),
        shapes: vec![square()],
        weathers: vec![ClimateWeather {
            weather: id(weather),
            fallback: openfnv_data::ClimateChance { chance: 100 },
            global: None,
        }],
        weather_override,
        weather_priority,
        imposter_refs: Vec::new(),
    }
}

fn cell_with_regions(world: &mut World, space: FormHandle, regions: Vec<u32>) -> CellHandle {
    let cell_form = add(world, 0x900, RecordKind::Cell);
    let mut cell_data = cell_value(0, 0);
    cell_data.regions = regions.into_iter().map(id).collect();

    world
        .add_cell(cell_form, cell_data, Some(space))
        .expect("cell")
}

fn world_with_space() -> (World, FormHandle) {
    let mut world = World::new();
    let space = add(&mut world, 0x800, RecordKind::Worldspace);

    (world, space)
}

fn selected_cell_region(world: &mut World, space: FormHandle, regions: Vec<u32>) -> Option<String> {
    let cell = cell_with_regions(world, space, regions);

    world
        .cell_region_at(cell, space, Position::from_xy(5.0, 5.0))
        .and_then(|region| region.editor_id.clone())
}

#[test]
fn finds_the_highest_weight_region_containing_a_point() {
    let mut world = World::new();
    let space = add(&mut world, 0x800, RecordKind::Worldspace);
    let region_form = add(&mut world, 0x801, RecordKind::Region);
    world
        .set_region(
            region_form,
            Region {
                editor_id: Some("TestRegion".to_string()),
                worldspace: Some(id(0x800)),
                shapes: vec![square()],
                ..Region::default()
            },
        )
        .expect("region");

    let region = world
        .region_at(space, Position::from_xy(5.0, 5.0))
        .expect("inside region");

    assert_eq!(region.editor_id.as_deref(), Some("TestRegion"));
    assert!(
        world
            .region_at(space, Position::from_xy(20.0, 5.0))
            .is_none()
    );
}

#[test]
fn selects_a_cell_weather_region_by_override_then_priority() {
    let mut world = World::new();
    let space = add(&mut world, 0x800, RecordKind::Worldspace);

    for (raw, weather, weather_override, weather_priority) in [
        (0x810, 0x820, false, 100),
        (0x811, 0x821, true, 50),
        (0x812, 0x822, false, 40),
    ] {
        let form = add(&mut world, raw, RecordKind::Region);
        world
            .set_region(
                form,
                weather_region(0x800, weather, weather_override, weather_priority),
            )
            .expect("region");
    }

    assert_eq!(
        selected_cell_region(&mut world, space, vec![0x810, 0x811, 0x812]).as_deref(),
        Some("Region821")
    );
}

#[test]
fn cell_region_selection_keeps_the_last_listed_tie() {
    let mut world = World::new();
    let space = add(&mut world, 0x800, RecordKind::Worldspace);
    let first = add(&mut world, 0x810, RecordKind::Region);
    let second = add(&mut world, 0x811, RecordKind::Region);
    world
        .set_region(first, weather_region(0x800, 0x820, false, 50))
        .expect("first");
    world
        .set_region(second, weather_region(0x800, 0x821, false, 50))
        .expect("second");

    assert_eq!(
        selected_cell_region(&mut world, space, vec![0x810, 0x811]).as_deref(),
        Some("Region821")
    );
}

#[test]
fn region_selection_does_not_use_regions_outside_the_cell_list() {
    let (mut world, space) = world_with_space();
    let listed = add(&mut world, 0x810, RecordKind::Region);
    let unlisted = add(&mut world, 0x811, RecordKind::Region);
    world
        .set_region(listed, weather_region(0x800, 0x820, false, 50))
        .expect("listed");
    world
        .set_region(unlisted, weather_region(0x800, 0x821, true, 100))
        .expect("unlisted");

    let cell = cell_with_regions(&mut world, space, vec![0x810]);
    let in_cell = world
        .cell_region_at(cell, space, Position::from_xy(5.0, 5.0))
        .and_then(|region| region.editor_id.as_deref());
    let geometric = world
        .region_at(space, Position::from_xy(5.0, 5.0))
        .and_then(|region| region.editor_id.as_deref());

    assert_eq!(in_cell, Some("Region820"));
    assert_eq!(geometric, Some("Region820"));
}

#[test]
fn active_regions_supply_imposter_references_from_the_cell_list() {
    let (mut world, space) = world_with_space();
    let listed = add(&mut world, 0x820, RecordKind::Region);
    let unlisted = add(&mut world, 0x821, RecordKind::Region);
    let other_space = add(&mut world, 0x822, RecordKind::Region);
    let mut listed_data = weather_region(0x800, 0x830, false, 50);
    listed_data.imposter_refs = vec![id(0xa00), id(0xa01)];
    world.set_region(listed, listed_data).expect("listed");

    let mut unlisted_data = weather_region(0x800, 0x831, false, 50);
    unlisted_data.imposter_refs = vec![id(0xa02)];
    world.set_region(unlisted, unlisted_data).expect("unlisted");

    let mut other_data = weather_region(0x801, 0x832, false, 50);
    other_data.imposter_refs = vec![id(0xa03)];
    world.set_region(other_space, other_data).expect("other");

    let cell = cell_with_regions(&mut world, space, vec![0x820, 0x822]);
    let active = world.cell_imposter_refs_at(cell, space, Position::from_xy(5.0, 5.0));
    let outside = world.cell_imposter_refs_at(cell, space, Position::from_xy(20.0, 5.0));

    assert_eq!(active, [id(0xa00), id(0xa01)]);
    assert!(outside.is_empty());
}

#[test]
fn region_selection_lets_a_weather_region_replace_one_without_weather() {
    let mut world = World::new();
    let space = add(&mut world, 0x800, RecordKind::Worldspace);
    let plain = add(&mut world, 0x810, RecordKind::Region);
    let weather = add(&mut world, 0x811, RecordKind::Region);
    let mut plain_data = weather_region(0x800, 0x820, false, 50);
    plain_data.weathers.clear();
    plain_data.editor_id = Some("Plain".to_string());
    world.set_region(plain, plain_data).expect("plain");
    world
        .set_region(weather, weather_region(0x800, 0x821, false, 10))
        .expect("weather");

    assert_eq!(
        selected_cell_region(&mut world, space, vec![0x811, 0x810]).as_deref(),
        Some("Region821")
    );
}
