//! Reference teleport, interior lighting and record-kind detail tests.

use super::*;
use crate::Cell;

#[test]
fn decodes_a_reference_teleport() {
    let base = 0x900u32.to_le_bytes();
    let transform = [0.0f32; 6].map(f32::to_le_bytes).concat();
    let mut xtel = Vec::new();
    xtel.extend_from_slice(&0x801u32.to_le_bytes());

    for value in [1.0f32, 2.0, 3.0, 0.1, 0.2, 0.3] {
        xtel.extend_from_slice(&value.to_le_bytes());
    }

    xtel.extend_from_slice(&[0, 0, 0, 0]);

    let reference = Reference::decode(
        RecordFlags::from_raw(0),
        fields([(b"NAME", &base), (b"DATA", &transform), (b"XTEL", &xtel)]),
    )
    .expect("reference");
    let teleport = reference.teleport.expect("teleport");

    assert_eq!(teleport.door, FormId::from_raw(0x801));
    assert_eq!(teleport.transform.position.z, 3.0);
    assert_eq!(teleport.transform.rotation.yaw, 0.3);
}

#[test]
fn decodes_interior_lighting() {
    let mut lighting = vec![10, 20, 30, 0, 40, 50, 60, 0, 70, 80, 90, 0];

    for value in [100.0f32, 200.0] {
        lighting.extend_from_slice(&value.to_le_bytes());
    }

    lighting.extend_from_slice(&0x1234u32.to_le_bytes());
    lighting.extend_from_slice(&0x5678u32.to_le_bytes());

    for value in [0.5f32, 300.0, 1.2] {
        lighting.extend_from_slice(&value.to_le_bytes());
    }

    lighting.extend_from_slice(&0u32.to_le_bytes());

    let cell = Cell::decode(fields([(b"XCLL", &lighting)])).expect("cell");
    let lighting = cell.lighting.expect("lighting");

    assert_eq!(
        (
            lighting.ambient.red,
            lighting.ambient.green,
            lighting.ambient.blue,
            lighting.ambient.alpha
        ),
        (10, 20, 30, 0)
    );
    assert_eq!(lighting.fog_far, 200.0);
    assert_eq!(lighting.directional_z, 0x5678);
}

#[test]
fn decodes_reference_links_open_default_and_lock_data() {
    let base = 0x900u32.to_le_bytes();
    let transform = [0.0f32; 6].map(f32::to_le_bytes).concat();
    let linked = 0x801u32.to_le_bytes();
    let mut xloc = vec![0u8; 20];
    xloc[0] = 50;
    xloc[4..8].copy_from_slice(&0x802u32.to_le_bytes());
    xloc[8] = 1;
    xloc[12..16].copy_from_slice(&2u32.to_le_bytes());

    let reference = Reference::decode(
        RecordFlags::from_raw(0),
        fields([
            (b"NAME", &base),
            (b"DATA", &transform),
            (b"XLKR", &linked),
            (b"ONAM", &[]),
            (b"XLOC", &xloc),
        ]),
    )
    .expect("reference");

    assert_eq!(reference.linked_ref, Some(FormId::from_raw(0x801)));
    assert!(reference.open_by_default);

    let lock = reference.lock.expect("lock");
    assert_eq!(lock.level, 50);
    assert_eq!(lock.key, Some(FormId::from_raw(0x802)));
    assert!(lock.locked);
    assert_eq!(lock.broken_stage, 2);
}

#[test]
fn decodes_compact_lock_data() {
    let base = 0x900u32.to_le_bytes();
    let transform = [0.0f32; 6].map(f32::to_le_bytes).concat();
    let mut compact_xloc = vec![0u8; 12];
    compact_xloc[0] = 25;
    compact_xloc[4..8].copy_from_slice(&0x803u32.to_le_bytes());
    compact_xloc[8] = 1;

    let compact = Reference::decode(
        RecordFlags::from_raw(0),
        fields([
            (b"NAME", &base),
            (b"DATA", &transform),
            (b"XLOC", &compact_xloc),
        ]),
    )
    .expect("compact lock");
    let compact_lock = compact.lock.expect("compact lock data");
    assert_eq!(compact_lock.level, 25);
    assert_eq!(compact_lock.key, Some(FormId::from_raw(0x803)));
    assert!(compact_lock.locked);
    assert_eq!(compact_lock.broken_stage, 0);

    assert!(matches!(
        Reference::decode(
            RecordFlags::from_raw(0),
            fields([
                (b"NAME", &base),
                (b"DATA", &transform),
                (b"XLOC", &[0u8; 8])
            ]),
        ),
        Err(DataError::WrongSize { expected: 9, .. })
    ));
}

#[test]
fn decodes_reference_and_cell_ownership() {
    let base = 0x900u32.to_le_bytes();
    let transform = [0.0f32; 6].map(f32::to_le_bytes).concat();
    let owner = 0x801u32.to_le_bytes();
    let rank = (-2i32).to_le_bytes();

    let reference = Reference::decode(
        RecordFlags::from_raw(0),
        fields([
            (b"NAME", &base),
            (b"DATA", &transform),
            (b"XOWN", &owner),
            (b"XRNK", &rank),
        ]),
    )
    .expect("reference");

    assert_eq!(reference.owner, Some(FormId::from_raw(0x801)));
    assert_eq!(reference.faction_rank, -2);

    let zero = 0u32.to_le_bytes();
    let unowned = Reference::decode(
        RecordFlags::from_raw(0),
        fields([(b"NAME", &base), (b"DATA", &transform), (b"XOWN", &zero)]),
    )
    .expect("unowned reference");
    assert_eq!(unowned.owner, None);
    assert_eq!(unowned.faction_rank, 0);

    let cell = Cell::decode(fields([(b"XOWN", &owner), (b"XRNK", &rank)])).expect("cell");
    assert_eq!(cell.owner, Some(FormId::from_raw(0x801)));
    assert_eq!(cell.faction_rank, -2);
    assert_eq!(
        Cell::decode(fields([(b"XOWN", &zero)]))
            .expect("cell")
            .owner,
        None
    );
}

#[test]
fn classifies_doors_and_water_separately() {
    assert_eq!(
        RecordKind::from_signature(sig(b"DOOR")),
        Some(RecordKind::Door)
    );
    assert_eq!(
        RecordKind::from_signature(sig(b"WATR")),
        Some(RecordKind::Water)
    );
}
