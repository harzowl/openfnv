//! Cell spawn tests.

use super::*;
use crate::Spawn;

#[test]
fn stores_a_cell_spawn() {
    let (mut world, _, _, cell) = world_with_cell();
    let spawn = Spawn {
        position: Vector3 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        },
        rotation: Vector3 {
            x: 0.0,
            y: 0.0,
            z: 1.5,
        },
    };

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
                position: Vector3::default(),
                rotation: Vector3::default(),
            }
        ),
        Err(WorldError::StaleCell)
    ));
}
