//! Cell spawn tests.

use super::*;
use crate::Spawn;
use openfnv_data::{Rotation, Transform};

fn marker() -> Spawn {
    Spawn {
        transform: Transform::new(
            Vector3 {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
            Rotation::new(0.0, 0.0, 1.5),
        ),
    }
}

#[test]
fn stores_a_cell_spawn() {
    let (mut world, _, _, cell) = world_with_cell();
    let spawn = marker();

    world.set_spawn(cell, spawn).expect("spawn");

    assert_eq!(world.spawn(cell), Some(spawn));
}

#[test]
fn rejects_a_spawn_for_a_removed_cell() {
    let (mut world, _, _, cell) = world_with_cell();

    world.remove_cell(cell);

    assert!(world.spawn(cell).is_none());
    assert!(matches!(
        world.set_spawn(
            cell,
            Spawn {
                transform: Transform::default(),
            }
        ),
        Err(WorldError::StaleCell)
    ));
}

#[test]
fn falls_back_to_the_cell_centre_and_terrain_height() {
    let (mut world, _, _, cell) = world_with_cell();

    world
        .set_landscape(cell, landscape_value())
        .expect("landscape");

    let spawn = world.entry_spawn(cell).expect("spawn");

    assert_eq!(spawn.transform.position.x, 4096.0 + 2048.0);
    assert_eq!(spawn.transform.position.y, 8192.0 + 2048.0);
    assert_eq!(spawn.transform.position.z, 800.0);
    assert_eq!(spawn.transform.rotation, Rotation::default());
}

#[test]
fn prefers_a_marker_over_the_cell_centre() {
    let (mut world, _, _, cell) = world_with_cell();
    let marker = marker();

    world
        .set_landscape(cell, landscape_value())
        .expect("landscape");
    world.set_spawn(cell, marker).expect("marker");

    assert_eq!(world.entry_spawn(cell), Some(marker));
}

#[test]
fn a_cell_without_a_landscape_has_no_entry_spawn() {
    let (world, _, _, cell) = world_with_cell();

    assert!(world.entry_spawn(cell).is_none());
}
