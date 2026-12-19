//! Reference enable-state and window selection tests.

use openfnv_core::FormId;
use openfnv_data::{
    Cell as CellData, EnableParent, Extents, ObjectBounds, Position, PrimitiveKind, RecordKind,
    Reference as ReferenceData, ReferencePrimitive, Rotation, Static, Transform,
};

use crate::{CellHandle, FormHandle, World};

use super::{add, world_with_worldspace_cell};

fn reference(base: FormId, x: f32, y: f32) -> ReferenceData {
    ReferenceData {
        editor_id: None,
        base,
        transform: Transform::new(Position::new(x, y, 0.0), Rotation::default()),
        scale: 1.0,
        initially_disabled: false,
        enable_parent: None,
        teleport: None,
        ..Default::default()
    }
}

fn exterior() -> (World, FormHandle, FormHandle, CellHandle) {
    let (mut world, space, cell) = world_with_worldspace_cell(0, 0);
    let stat = add(&mut world, 0x801, RecordKind::Static);

    (world, space, stat, cell)
}

fn place(
    world: &mut World,
    raw: u32,
    base: FormHandle,
    cell: CellHandle,
    value: ReferenceData,
) -> crate::ReferenceHandle {
    let form = add(world, raw, RecordKind::Reference);

    world
        .place_reference(form, base, cell, value)
        .expect("reference")
}

#[test]
fn filters_initially_disabled_references() {
    let (mut world, _space, stat, cell) = exterior();
    let enabled = place(
        &mut world,
        0xa00,
        stat,
        cell,
        reference(FormId::from_raw(0x801), 10.0, 10.0),
    );
    let mut disabled_value = reference(FormId::from_raw(0x801), 20.0, 20.0);
    disabled_value.initially_disabled = true;

    let disabled = place(&mut world, 0xa01, stat, cell, disabled_value);

    assert!(world.reference_enabled(enabled));
    assert!(!world.reference_enabled(disabled));
    assert_eq!(world.references_in_window(cell, 0), [enabled]);
}

#[test]
fn follows_enable_parent_and_inverts() {
    let (mut world, _space, stat, cell) = exterior();
    let mut root_value = reference(FormId::from_raw(0x801), 10.0, 10.0);
    root_value.initially_disabled = true;

    let root = place(&mut world, 0xa00, stat, cell, root_value);
    let mut follower_value = reference(FormId::from_raw(0x801), 20.0, 20.0);
    follower_value.enable_parent = Some(EnableParent {
        parent: FormId::from_raw(0xa00),
        opposite: false,
    });

    let follower = place(&mut world, 0xa01, stat, cell, follower_value);
    let mut opposite_value = reference(FormId::from_raw(0x801), 30.0, 30.0);
    opposite_value.initially_disabled = true;
    opposite_value.enable_parent = Some(EnableParent {
        parent: FormId::from_raw(0xa00),
        opposite: true,
    });

    let opposite = place(&mut world, 0xa02, stat, cell, opposite_value);

    assert!(!world.reference_enabled(root));
    assert!(!world.reference_enabled(follower));
    assert!(world.reference_enabled(opposite));
}

#[test]
fn falls_back_to_own_flag_when_parent_is_missing() {
    let (mut world, _space, stat, cell) = exterior();
    let mut missing_value = reference(FormId::from_raw(0x801), 10.0, 10.0);
    missing_value.enable_parent = Some(EnableParent {
        parent: FormId::from_raw(0xdead),
        opposite: false,
    });

    let missing = place(&mut world, 0xa00, stat, cell, missing_value);
    let mut non_reference_value = reference(FormId::from_raw(0x801), 20.0, 20.0);
    non_reference_value.initially_disabled = true;
    non_reference_value.enable_parent = Some(EnableParent {
        parent: FormId::from_raw(0x801),
        opposite: false,
    });

    let non_reference = place(&mut world, 0xa01, stat, cell, non_reference_value);

    assert!(world.reference_enabled(missing));
    assert!(!world.reference_enabled(non_reference));
}

#[test]
fn stops_on_enable_parent_cycles() {
    let (mut world, _space, stat, cell) = exterior();
    let mut first_value = reference(FormId::from_raw(0x801), 10.0, 10.0);
    first_value.enable_parent = Some(EnableParent {
        parent: FormId::from_raw(0xa01),
        opposite: false,
    });

    let first = place(&mut world, 0xa00, stat, cell, first_value);
    let mut second_value = reference(FormId::from_raw(0x801), 20.0, 20.0);
    second_value.enable_parent = Some(EnableParent {
        parent: FormId::from_raw(0xa00),
        opposite: false,
    });

    let second = place(&mut world, 0xa01, stat, cell, second_value);

    assert!(world.reference_enabled(first));
    assert!(world.reference_enabled(second));
}

#[test]
fn filters_persistent_references_by_position_and_state() {
    let (mut world, space, stat, cell) = exterior();
    let persistent_form = add(&mut world, 0x901, RecordKind::Cell);
    let persistent = world
        .add_cell(persistent_form, CellData::default(), Some(space))
        .expect("persistent cell");
    let cell_ref = place(
        &mut world,
        0xa00,
        stat,
        cell,
        reference(FormId::from_raw(0x801), 10.0, 10.0),
    );
    let persistent_ref = place(
        &mut world,
        0xb00,
        stat,
        persistent,
        reference(FormId::from_raw(0x801), 20.0, 20.0),
    );
    place(
        &mut world,
        0xb01,
        stat,
        persistent,
        reference(FormId::from_raw(0x801), 5000.0, 20.0),
    );

    let mut disabled_value = reference(FormId::from_raw(0x801), 30.0, 30.0);
    disabled_value.initially_disabled = true;
    place(&mut world, 0xb02, stat, persistent, disabled_value);

    assert_eq!(
        world.references_in_window(cell, 0),
        [cell_ref, persistent_ref]
    );
}

#[test]
fn exposes_reference_primitive_and_base_object_bounds() {
    let (mut world, _space, stat, cell) = exterior();
    let bounds = ObjectBounds {
        min: Position::new(-80.0, -104.0, -140.0),
        max: Position::new(80.0, 104.0, 140.0),
    };
    world
        .set_static(
            stat,
            Static {
                bounds: Some(bounds),
                ..Static::default()
            },
        )
        .expect("static");

    let primitive = ReferencePrimitive {
        kind: PrimitiveKind::Box,
        half_extents: Extents::new(80.0, 104.0, 140.0),
    };
    let mut value = reference(FormId::from_raw(0x801), 10.0, 20.0);
    value.primitive = Some(primitive);
    place(&mut world, 0xa00, stat, cell, value);

    let form = FormId::from_raw(0xa00);

    assert_eq!(world.reference_primitive(form), Some(primitive));
    assert_eq!(world.reference_base_bounds(form), Some(bounds));
}
