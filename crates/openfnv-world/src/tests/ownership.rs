//! Runtime reference and cell ownership state tests.

use openfnv_core::FormId;
use openfnv_data::{
    Cell as CellData, Named, Position, RecordKind, Reference as ReferenceData, Rotation, Transform,
};

use super::{add, id, world_with_cell};

fn reference(base: FormId, owner: Option<FormId>, faction_rank: i32) -> ReferenceData {
    ReferenceData {
        base,
        transform: Transform::new(Position::ZERO, Rotation::ZERO),
        owner,
        metadata: openfnv_data::ReferenceMetadata {
            faction_rank,
            ..openfnv_data::ReferenceMetadata::default()
        },
        ..ReferenceData::default()
    }
}

#[test]
fn stores_record_and_runtime_reference_ownership() {
    let (mut world, stat, _, cell) = world_with_cell();
    let form = add(&mut world, 0xa00, RecordKind::Reference);
    world
        .place_reference(form, stat, cell, reference(id(0x800), Some(id(0x810)), 2))
        .expect("reference");

    assert_eq!(world.reference_owner(id(0xa00)), Some(id(0x810)));
    assert_eq!(world.reference_owner_rank(id(0xa00)), Some(2));

    world.set_reference_owner(id(0xa00), Some(id(0x811)));
    assert_eq!(world.reference_owner(id(0xa00)), Some(id(0x811)));
    assert_eq!(world.reference_owner_rank(id(0xa00)), Some(2));

    world.set_reference_owner(id(0xa00), None);
    assert_eq!(world.reference_owner(id(0xa00)), None);

    assert_eq!(world.reference_owner(id(0xa01)), None);
}

#[test]
fn stores_cell_ownership_and_temporary_public_state() {
    let (mut world, _stat, cell_form, cell) = world_with_cell();
    let data = CellData {
        named: Named::default(),
        ownership: openfnv_data::CellOwnership {
            owner: Some(id(0x820)),
            faction_rank: 3,
        },
        ..CellData::default()
    };
    world.upsert_cell(cell_form, data, None).expect("cell data");

    assert_eq!(world.cell_owner(cell), Some(id(0x820)));
    assert_eq!(world.cell_owner_rank(cell), Some(3));
    assert!(world.set_cell_owner(cell, id(0x821)));
    assert_eq!(world.cell_owner(cell), Some(id(0x821)));
    assert_eq!(world.cell_owner_rank(cell), Some(3));

    world
        .upsert_cell(
            cell_form,
            CellData {
                ownership: openfnv_data::CellOwnership {
                    faction_rank: -1,
                    ..openfnv_data::CellOwnership::default()
                },
                ..CellData::default()
            },
            None,
        )
        .expect("sentinel rank");
    assert_eq!(world.cell_owner(cell), Some(id(0x821)));
    assert_eq!(world.cell_owner_rank(cell), Some(0));

    assert!(!world.cell_is_public(cell));
    assert!(world.set_cell_temp_public(cell, true));
    assert!(world.cell_temp_public(cell));
    assert!(world.cell_is_public(cell));
    assert!(world.set_cell_temp_public(cell, false));
    assert!(!world.cell_temp_public(cell));
    assert!(!world.cell_is_public(cell));

    assert!(world.set_cell_public(cell, true));
    assert!(world.cell_is_public(cell));
    assert!(!world.cell_temp_public(cell));
}
