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
fn classifies_doors_separately() {
    assert_eq!(
        RecordKind::from_signature(sig(b"DOOR")),
        Some(RecordKind::Door)
    );
}
