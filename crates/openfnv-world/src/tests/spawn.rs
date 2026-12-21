//! Cell spawn tests.

use super::*;
use crate::Spawn;
use openfnv_core::Radians;
use openfnv_data::{Cell as CellData, Named, Position, Rotation, Static, Teleport, Transform};

fn base(world: &mut World, raw: u32, kind: RecordKind, editor_id: Option<&str>) -> FormHandle {
    let form = add(world, raw, kind);

    if kind == RecordKind::Static {
        world
            .set_static(
                form,
                Static {
                    editor_id: editor_id.map(str::to_string),
                    model: None,
                    script: None,
                },
            )
            .expect("static");
    }

    form
}

fn place_at(
    world: &mut World,
    cell: CellHandle,
    base: FormHandle,
    raw: u32,
    position: Position,
    yaw: f32,
    teleport: Option<Teleport>,
) -> ReferenceHandle {
    let form = add(world, raw, RecordKind::Reference);
    let base_id = world.form_data(base).expect("base").id();
    let data = ReferenceData {
        editor_id: None,
        base: base_id,
        transform: Transform::new(position, Rotation::yaw(Radians::new(yaw))),

        enable_parent: None,
        teleport,
        ..Default::default()
    };

    world
        .place_reference(form, base, cell, data)
        .expect("reference")
}

fn place(
    world: &mut World,
    cell: CellHandle,
    base: FormHandle,
    raw: u32,
    position: Position,
) -> ReferenceHandle {
    place_at(world, cell, base, raw, position, 0.0, None)
}

fn point(x: f32, y: f32, z: f32) -> Position {
    Position::new(x, y, z)
}

fn place_all(world: &mut World, cell: CellHandle, entries: &[(FormHandle, u32, Position)]) {
    for &(base, raw, position) in entries {
        place(world, cell, base, raw, position);
    }
}

fn spawn_after(
    world: &mut World,
    cell: CellHandle,
    entries: &[(FormHandle, u32, Position)],
) -> Spawn {
    place_all(world, cell, entries);

    world.entry_spawn(cell).expect("spawn")
}

fn static_base(world: &mut World) -> FormHandle {
    base(world, 0x804, RecordKind::Static, None)
}

fn other_base(world: &mut World) -> FormHandle {
    base(world, 0x805, RecordKind::Other, None)
}

fn static_and_other(world: &mut World) -> (FormHandle, FormHandle) {
    (static_base(world), other_base(world))
}

fn marker_spawn(markers: &[(&str, u32, Position, f32)]) -> Spawn {
    let (mut world, _, _, cell) = world_with_cell();

    for (index, &(name, raw, position, yaw)) in markers.iter().enumerate() {
        let marker = base(&mut world, raw, RecordKind::Static, Some(name));
        place_at(
            &mut world,
            cell,
            marker,
            0xa30 + index as u32,
            position,
            yaw,
            None,
        );
    }

    world.entry_spawn(cell).expect("spawn")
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
fn prefers_coc_heading_over_xmarker_heading() {
    let spawn = marker_spawn(&[
        ("XMarker", 0x3b, point(5000.0, 9000.0, 10.0), 1.0),
        ("XMarkerHeading", 0x34, point(5100.0, 9000.0, 20.0), 2.0),
        ("COCMarkerHeading", 0x32, point(5200.0, 9000.0, 30.0), 3.0),
    ]);

    assert_eq!(spawn.transform.position, point(5200.0, 9000.0, 30.0));
    assert_eq!(spawn.transform.rotation.yaw, 3.0);
}

#[test]
fn prefers_xmarker_heading_over_xmarker_and_keeps_plain_marker_rotation() {
    let heading = marker_spawn(&[
        ("XMarker", 0x3b, point(5000.0, 9000.0, 10.0), 1.0),
        ("XMarkerHeading", 0x34, point(5100.0, 9000.0, 20.0), 2.0),
    ]);

    assert_eq!(heading.transform.position, point(5100.0, 9000.0, 20.0));
    assert_eq!(heading.transform.rotation.yaw, 2.0);

    let plain = marker_spawn(&[("XMarker", 0x3b, point(5000.0, 9000.0, 10.0), 1.0)]);

    assert_eq!(plain.transform.position, point(5000.0, 9000.0, 10.0));
    assert_eq!(plain.transform.rotation, Rotation::default());
}

#[test]
fn ignores_a_custom_static_reusing_a_marker_editor_id() {
    let (mut world, _, _, cell) = world_with_cell();
    let fake = base(
        &mut world,
        0x804,
        RecordKind::Static,
        Some("XMarkerHeading"),
    );

    place_at(
        &mut world,
        cell,
        fake,
        0xa00,
        point(5000.0, 9000.0, 10.0),
        1.0,
        None,
    );

    let spawn = world.entry_spawn(cell).expect("spawn");

    assert_eq!(spawn.transform.position, point(5000.0, 9000.0, 10.0));
    assert_eq!(spawn.transform.rotation, Rotation::default());
}

#[test]
fn uses_persistent_references_positioned_in_an_exterior_cell() {
    let (mut world, _, _, cell) = world_with_cell();
    let persistent_form = add(&mut world, 0x901, RecordKind::Cell);
    let persistent = world
        .add_cell(persistent_form, CellData::default(), None)
        .expect("persistent cell");
    let marker = base(&mut world, 0x34, RecordKind::Static, Some("XMarkerHeading"));

    place_at(
        &mut world,
        persistent,
        marker,
        0xb00,
        point(6000.0, 10_000.0, 30.0),
        4.0,
        None,
    );
    place_at(
        &mut world,
        persistent,
        marker,
        0xb01,
        point(12_000.0, 10_000.0, 40.0),
        5.0,
        None,
    );

    let spawn = world.entry_spawn(cell).expect("spawn");

    assert_eq!(spawn.transform.position, point(6000.0, 10_000.0, 30.0));
    assert_eq!(spawn.transform.rotation.yaw, 4.0);
}

fn place_teleport_doors(
    world: &mut World,
    cell: CellHandle,
    other: CellHandle,
    door_base: FormHandle,
    target_form: openfnv_core::FormId,
) {
    place_at(
        world,
        cell,
        door_base,
        0xa00,
        point(5000.0, 9000.0, 10.0),
        0.0,
        Some(Teleport {
            door: target_form,
            transform: Transform::default(),
        }),
    );
    place_at(
        world,
        other,
        door_base,
        target_form.raw(),
        point(1.0, 2.0, 3.0),
        0.0,
        Some(Teleport {
            door: id(0xa00),
            transform: Transform::new(
                point(5300.0, 9300.0, 40.0),
                Rotation::yaw(Radians::new(0.75)),
            ),
        }),
    );
}

#[test]
fn follows_a_doors_teleport_destination_before_marker_headings_and_statics() {
    let (mut world, _, _, cell) = world_with_cell();
    let other = add_second_cell(&mut world);
    let door_base = base(&mut world, 0x803, RecordKind::Door, None);
    let heading_base = base(&mut world, 0x34, RecordKind::Static, Some("XMarkerHeading"));
    let (static_base, _) = static_and_other(&mut world);
    let target_form = id(0xa01);

    place(
        &mut world,
        cell,
        heading_base,
        0xa04,
        point(5400.0, 9000.0, 50.0),
    );
    place_teleport_doors(&mut world, cell, other, door_base, target_form);
    place(
        &mut world,
        cell,
        static_base,
        0xa02,
        point(5100.0, 9000.0, 20.0),
    );

    let spawn = world.entry_spawn(cell).expect("spawn");

    assert_eq!(spawn.transform.position, point(5300.0, 9300.0, 40.0));
    assert_eq!(spawn.transform.rotation.yaw, 0.75);
}

#[test]
fn prefers_a_static_reference_over_other_references() {
    let (mut world, _, _, cell) = world_with_cell();
    let (static_base, other_base) = static_and_other(&mut world);

    let spawn = spawn_after(
        &mut world,
        cell,
        &[
            (other_base, 0xa00, point(5000.0, 9000.0, 10.0)),
            (static_base, 0xa01, point(5100.0, 9000.0, 20.0)),
            (static_base, 0xa02, point(5200.0, 9000.0, 30.0)),
        ],
    );

    assert_eq!(spawn.transform.position, point(5200.0, 9000.0, 30.0));
}

#[test]
fn falls_back_to_the_earliest_usable_reference() {
    let (mut world, _, _, cell) = world_with_cell();
    let (_, other_base) = static_and_other(&mut world);

    let spawn = spawn_after(
        &mut world,
        cell,
        &[
            (other_base, 0xaa0, point(5000.0, 9000.0, 10.0)),
            (other_base, 0xaa1, point(5200.0, 9000.0, 30.0)),
        ],
    );

    assert_eq!(spawn.transform.position, point(5000.0, 9000.0, 10.0));
}

#[test]
fn ignores_deleted_and_out_of_cell_references() {
    let (mut world, _, _, cell) = world_with_cell();
    let marker_base = base(&mut world, 0x34, RecordKind::Static, Some("XMarkerHeading"));
    let (_, other_base) = static_and_other(&mut world);
    let deleted_form = add_form_with_flags(&mut world, 0xa00, 0x20);
    let base_id = world.form_data(marker_base).expect("base").id();

    world
        .place_reference(
            deleted_form,
            marker_base,
            cell,
            ReferenceData {
                editor_id: None,
                base: base_id,
                transform: Transform::new(point(5000.0, 9000.0, 10.0), Rotation::default()),

                enable_parent: None,
                teleport: None,
                ..Default::default()
            },
        )
        .expect("deleted");
    place(
        &mut world,
        cell,
        other_base,
        0xa01,
        point(9000.0, 9000.0, 20.0),
    );
    place(
        &mut world,
        cell,
        other_base,
        0xa02,
        point(5200.0, 9200.0, 30.0),
    );

    let spawn = world.entry_spawn(cell).expect("spawn");

    assert_eq!(spawn.transform.position, point(5200.0, 9200.0, 30.0));
}

fn exterior_water_cell(world: &mut World, cell_form: FormHandle, water: f32) {
    world
        .upsert_cell(
            cell_form,
            CellData {
                named: Named {
                    flags: 0x2,
                    ..Named::default()
                },
                grid: Some(CellGrid { x: 1, y: 2 }),
                water_height: Some(water),
                ..CellData::default()
            },
            None,
        )
        .expect("cell");
}

#[test]
fn raises_an_exterior_entry_to_land_and_water_height() {
    let (mut world, _, cell_form, cell) = world_with_cell();
    let marker_base = base(&mut world, 0x3b, RecordKind::Static, Some("XMarker"));

    place(
        &mut world,
        cell,
        marker_base,
        0xa00,
        point(5000.0, 9000.0, 100.0),
    );
    world
        .set_landscape(cell, landscape_value())
        .expect("landscape");
    exterior_water_cell(&mut world, cell_form, 900.0);

    let spawn = world.entry_spawn(cell).expect("spawn");

    assert_eq!(spawn.transform.position.z, 900.0);

    exterior_water_cell(&mut world, cell_form, 500.0);

    let spawn = world.entry_spawn(cell).expect("spawn");

    assert_eq!(spawn.transform.position.z, 800.0);
}

fn add_form_with_flags(world: &mut World, raw: u32, flags: u32) -> FormHandle {
    world
        .add_form(id(raw), RecordKind::Reference, flags)
        .expect("reference form")
}
