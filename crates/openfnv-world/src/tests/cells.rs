//! Exterior cell window selection.

use openfnv_data::{Cell as CellData, Named, RecordKind};

use crate::World;

use super::{add, cell_value};

#[test]
fn selects_cells_within_the_exterior_window() {
    let mut world = World::new();
    let mut cells = Vec::new();

    for (raw, x, y) in [(0x800, 1, 2), (0x801, 2, 2), (0x802, 4, 2)] {
        let form = add(&mut world, raw, RecordKind::Cell);
        cells.push(
            world
                .add_cell(form, cell_value(x, y), None)
                .expect("exterior cell"),
        );
    }

    let interior = add(&mut world, 0x803, RecordKind::Cell);
    world
        .add_cell(
            interior,
            CellData {
                named: Named::default(),
                grid: None,
            },
            None,
        )
        .expect("interior cell");

    let around = world.cells_around(cells[0], 1);

    assert_eq!(around, [cells[0], cells[1]]);
    assert_eq!(world.cells_around(cells[2], 1), [cells[2]]);
}
