//! Deferred-entry spawn door preloading tests.

use openfnv_core::FormId;

use super::deferred::{deferred_fixture, reference_data};
use super::plugin_bytes::{group, header, record, tag, xclc};

fn teleport_reference_data(
    base: u32,
    position: [f32; 3],
    yaw: f32,
    door: u32,
    destination: [f32; 3],
    destination_yaw: f32,
) -> Vec<u8> {
    let mut data = Vec::new();
    data.extend_from_slice(&tag(b"NAME", &base.to_le_bytes()));

    let mut transform = Vec::new();

    for value in [position[0], position[1], position[2], 0.0, 0.0, yaw] {
        transform.extend_from_slice(&value.to_le_bytes());
    }

    data.extend_from_slice(&tag(b"DATA", &transform));

    let mut teleport = door.to_le_bytes().to_vec();

    for value in [
        destination[0],
        destination[1],
        destination[2],
        0.0,
        0.0,
        destination_yaw,
        0.0,
    ] {
        teleport.extend_from_slice(&value.to_le_bytes());
    }

    data.extend_from_slice(&tag(b"XTEL", &teleport));

    data
}

/// Builds a short plugin whose exterior cell links to a door in an interior cell.
fn spawn_door_plugin_bytes() -> Vec<u8> {
    let stat = record(b"STAT", 0x801, 0, tag(b"EDID", b"Rock\0"));
    let door = record(b"DOOR", 0x802, 0, tag(b"EDID", b"Door\0"));
    let worldspace = record(b"WRLD", 0x800, 0, tag(b"EDID", b"Wasteland\0"));
    let exterior = record(b"CELL", 0x900, 0, xclc(0, 0));
    let interior = record(b"CELL", 0x902, 0, tag(b"EDID", b"Interior\0"));
    let outside_door = record(
        b"REFR",
        0xa00,
        0,
        teleport_reference_data(0x802, [100.0, 100.0, 100.0], 0.0, 0xa01, [10.0; 3], 0.0),
    );
    let outside_static = record(b"REFR", 0xa02, 0, reference_data(0x801, 1500.0));
    let inside_door = record(
        b"REFR",
        0xa01,
        0,
        teleport_reference_data(
            0x802,
            [200.0, 200.0, 2000.0],
            0.0,
            0xa00,
            [1200.0, 2200.0, 3000.0],
            1.25,
        ),
    );
    let exterior_groups = [
        exterior,
        group(
            6,
            0x900,
            group(9, 0x900, [outside_door, outside_static].concat()),
        ),
    ];
    let interior_groups = [interior, group(6, 0x902, group(9, 0x902, inside_door))];
    let world_children = [
        worldspace,
        group(1, 0x800, exterior_groups.concat()),
        group(2, 0, interior_groups.concat()),
    ];

    [
        header(),
        stat,
        door,
        group(0, u32::from_le_bytes(*b"WRLD"), world_children.concat()),
    ]
    .concat()
}

#[test]
fn preloads_linked_load_door_cells_for_entry_spawn() {
    let bytes = spawn_door_plugin_bytes();
    let (_dir, mut world, mut cells) = deferred_fixture("spawn-door.esp", &bytes);
    let cell = world
        .cell_by_id(FormId::from_raw(0x900))
        .expect("exterior cell");
    cells
        .ensure_window(&mut world, cell, 0)
        .expect("initial window");

    let target_form = world.form(FormId::from_raw(0xa01)).expect("target form");
    assert!(world.reference_by_form(target_form).is_none());
    assert_eq!(cells.loaded_cell_count(), 1);
    assert_eq!(
        world
            .entry_spawn(cell)
            .expect("fallback spawn")
            .transform
            .position
            .x,
        1500.0
    );

    cells
        .preload_spawn_references(&mut world, cell)
        .expect("spawn preload");

    assert!(world.reference_by_form(target_form).is_some());
    assert_eq!(cells.loaded_cell_count(), 2);

    let spawn = world.entry_spawn(cell).expect("linked spawn");
    assert!((spawn.transform.position.x - 1200.0).abs() < 0.001);
    assert!((spawn.transform.position.y - 2200.0).abs() < 0.001);
    assert!((spawn.transform.position.z - 3000.0).abs() < 0.001);
    assert!((spawn.transform.rotation.yaw - 1.25).abs() < 0.001);
}
