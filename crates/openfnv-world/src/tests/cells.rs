//! Exterior cell window selection.

use openfnv_data::{Cell as CellData, Named, RecordKind, Worldspace};

use crate::World;

use super::{add, cell_value};

#[test]
fn selects_cells_within_the_exterior_window() {
    let mut world = World::new();
    let mut cells = Vec::new();

    for (raw, x, y) in [(0x800, 1, 2), (0x801, 2, 2), (0x802, 4, 2), (0x804, 3, 4)] {
        let form = add(&mut world, raw, RecordKind::Cell);
        cells.push(
            world
                .add_cell(form, cell_value(x, y), None)
                .expect("exterior cell"),
        );
    }

    let interior = add(&mut world, 0x803, RecordKind::Cell);
    world
        .add_cell(interior, CellData::default(), None)
        .expect("interior cell");

    let around = world.cells_around(cells[0], 1);

    assert_eq!(around, [cells[0], cells[1]]);
    assert_eq!(
        world.cells_around(cells[0], 2),
        [cells[0], cells[1], cells[3]]
    );
    assert_eq!(world.cells_around(cells[2], 1), [cells[2]]);
}

#[test]
fn finds_a_cell_by_grid_coordinate() {
    let mut world = World::new();
    let space_form = add(&mut world, 0x900, RecordKind::Worldspace);
    world
        .set_worldspace(space_form, openfnv_data::Worldspace::default())
        .expect("worldspace");

    let form = add(&mut world, 0x800, RecordKind::Cell);
    let cell = world
        .add_cell(form, cell_value(-18, 0), Some(space_form))
        .expect("cell");

    assert_eq!(world.cell_in_grid(space_form, -18, 0), Some(cell));
    assert_eq!(world.cell_in_grid(space_form, -17, 0), None);
}

fn water_worldspace() -> Worldspace {
    Worldspace {
        inheritance: openfnv_data::WorldspaceInheritance {
            default_water_height: -2300.0,
            ..openfnv_data::WorldspaceInheritance::default()
        },
        ..Worldspace::default()
    }
}

#[test]
fn resolves_cell_water_height_from_cell_or_worldspace() {
    let mut world = World::new();
    let space_form = add(&mut world, 0x900, RecordKind::Worldspace);
    world
        .set_worldspace(space_form, water_worldspace())
        .expect("worldspace");

    let wet = CellData {
        named: Named {
            flags: 0x2,
            ..Named::default()
        },
        ..CellData::default()
    };
    let cell_form = add(&mut world, 0x901, RecordKind::Cell);
    let inherited = world
        .add_cell(cell_form, wet.clone(), Some(space_form))
        .expect("inherited cell");
    let explicit_form = add(&mut world, 0x902, RecordKind::Cell);
    let explicit = world
        .add_cell(
            explicit_form,
            CellData {
                water_height: Some(-4200.0),
                ..wet
            },
            Some(space_form),
        )
        .expect("explicit cell");
    let dry_form = add(&mut world, 0x903, RecordKind::Cell);
    let dry = world
        .add_cell(
            dry_form,
            CellData {
                water_height: Some(100.0),
                ..CellData::default()
            },
            Some(space_form),
        )
        .expect("dry cell");

    assert_eq!(world.cell_water_height(inherited), Some(-2300.0));
    assert_eq!(world.cell_water_height(explicit), Some(-4200.0));
    assert_eq!(world.cell_water_height(dry), None);
}
