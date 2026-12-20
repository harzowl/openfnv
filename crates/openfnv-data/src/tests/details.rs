//! Reference teleport, interior lighting and record-kind detail tests.

use super::*;
use crate::{ActorBase, Cell, DataError, Eyes, Hair};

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

#[test]
fn decodes_hair_and_eye_records() {
    let hair = Hair::decode(fields([
        (b"EDID", b"HairBalding\0"),
        (b"FULL", b"Balding\0"),
        (b"MODL", b"Characters\\Hair\\HairBase.NIF\0"),
        (b"ICON", b"Characters\\Hair\\HairBalding.dds\0"),
        (b"DATA", &[5]),
    ]))
    .expect("hair");

    assert_eq!(hair.editor_id.as_deref(), Some("HairBalding"));
    assert_eq!(hair.name.as_deref(), Some("Balding"));
    assert_eq!(
        hair.model.as_deref(),
        Some("Characters\\Hair\\HairBase.NIF")
    );
    assert_eq!(hair.flags, 5);

    let eyes = Eyes::decode(fields([
        (b"EDID", b"EyeBlue\0"),
        (b"FULL", b"Blue\0"),
        (b"ICON", b"Characters\\Eyes\\EyeBlue.dds\0"),
        (b"DATA", &[1]),
    ]))
    .expect("eyes");

    assert_eq!(eyes.editor_id.as_deref(), Some("EyeBlue"));
    assert_eq!(eyes.name.as_deref(), Some("Blue"));
    assert_eq!(
        eyes.texture.as_deref(),
        Some("Characters\\Eyes\\EyeBlue.dds")
    );
    assert_eq!(eyes.flags, 1);
    assert_eq!(
        RecordKind::from_signature(Signature::new(*b"HAIR")),
        Some(RecordKind::Hair)
    );
    assert_eq!(
        RecordKind::from_signature(Signature::new(*b"EYES")),
        Some(RecordKind::Eyes)
    );
}

#[test]
fn decodes_race_hair_and_eye_colour_lists() {
    let mut hair_list = 0x0100_0c00u32.to_le_bytes().to_vec();
    hair_list.extend_from_slice(&0u32.to_le_bytes());
    hair_list.extend_from_slice(&0x0100_0c01u32.to_le_bytes());

    let mut eye_list = 0x0100_0d00u32.to_le_bytes().to_vec();
    eye_list.extend_from_slice(&0u32.to_le_bytes());

    let race = crate::Race::decode(fields([
        (b"EDID", b"Caucasian\0"),
        (b"HNAM", &hair_list),
        (b"ENAM", &eye_list),
    ]))
    .expect("race");

    assert_eq!(
        race.hair_styles,
        [FormId::from_raw(0x0100_0c00), FormId::from_raw(0x0100_0c01)]
    );
    assert_eq!(race.eye_colors, [FormId::from_raw(0x0100_0d00)]);
}

#[test]
fn decodes_static_object_bounds() {
    let mut obnd = Vec::new();

    for value in [-80i16, -104, -140, 80, 104, 140] {
        obnd.extend_from_slice(&value.to_le_bytes());
    }

    let stat = Static::decode(fields([(b"OBND", &obnd)])).expect("static");
    let bounds = stat.bounds.expect("object bounds");

    assert_eq!(bounds.min, crate::Position::new(-80.0, -104.0, -140.0));
    assert_eq!(bounds.max, crate::Position::new(80.0, 104.0, 140.0));
    assert_eq!(bounds.center(), crate::Position::ZERO);
    assert_eq!(
        bounds.half_extents(),
        crate::Extents::new(80.0, 104.0, 140.0)
    );
}

#[test]
fn decodes_reference_primitive_bounds() {
    let base = 0x0000_0800u32.to_le_bytes();
    let data = transform();
    let mut xprm = Vec::new();

    for value in [80.41f32, 104.69, 140.0, 0.8, 0.3, 0.2, 0.15] {
        xprm.extend_from_slice(&value.to_le_bytes());
    }

    xprm.extend_from_slice(&1u32.to_le_bytes());

    let reference = Reference::decode(
        RecordFlags::from_raw(0),
        fields([(b"NAME", &base), (b"DATA", &data), (b"XPRM", &xprm)]),
    )
    .expect("reference");
    let primitive = reference.primitive.expect("primitive");

    assert_eq!(primitive.kind, crate::PrimitiveKind::Box);
    assert_eq!(
        primitive.half_extents,
        crate::Extents::new(80.41, 104.69, 140.0)
    );
}

#[test]
fn decodes_furniture_records_with_bounds_markers_and_script() {
    let mut obnd = Vec::new();

    for value in [-128i16, -84, -50, 128, 84, 50] {
        obnd.extend_from_slice(&value.to_le_bytes());
    }

    let furniture = crate::Furniture::decode(fields([
        (b"EDID", b"VCG01DocMitchellCouch\0"),
        (b"FULL", b"Ruined Couch\0"),
        (b"MODL", b"Furniture\\Suburban\\SubCouchDirty01.NIF\0"),
        (b"OBND", &obnd),
        (b"MNAM", &[4, 0, 0, 0x40]),
        (b"SCRI", &0x0010_55b4u32.to_le_bytes()),
    ]))
    .expect("furniture");

    assert_eq!(
        furniture.editor_id.as_deref(),
        Some("VCG01DocMitchellCouch")
    );
    assert_eq!(furniture.name.as_deref(), Some("Ruined Couch"));
    assert_eq!(
        furniture.model.as_deref(),
        Some("Furniture\\Suburban\\SubCouchDirty01.NIF")
    );
    assert_eq!(furniture.marker_flags, [4, 0, 0, 0x40]);
    assert_eq!(furniture.script, Some(FormId::from_raw(0x0010_55b4)));
    assert_eq!(
        furniture.bounds.map(|bounds| bounds.half_extents()),
        Some(crate::Extents::new(128.0, 84.0, 50.0))
    );
    assert_eq!(
        RecordKind::from_signature(Signature::new(*b"FURN")),
        Some(RecordKind::Furniture)
    );
}

#[test]
fn maps_model_bearing_object_signatures() {
    for (signature, kind) in [
        (b"ACTI", RecordKind::Activator),
        (b"TACT", RecordKind::TalkingActivator),
        (b"TERM", RecordKind::Terminal),
        (b"PWAT", RecordKind::PlaceableWater),
        (b"TREE", RecordKind::Tree),
        (b"FURN", RecordKind::Furniture),
    ] {
        assert_eq!(
            RecordKind::from_signature(Signature::new(*signature)),
            Some(kind),
            "{signature:?}"
        );
    }
}

#[test]
fn decodes_race_icons_and_facegen_arrays() {
    let race = crate::Race::decode(fields([
        (b"NAM0", b""),
        (b"MNAM", b""),
        (b"INDX", &0u32.to_le_bytes()),
        (b"MODL", b"Characters\\Head\\HeadHuman.NIF\0"),
        (b"ICON", b"Characters\\Male\\HeadHumanOld.dds\0"),
        (b"INDX", &1u32.to_le_bytes()),
        (b"ICON", b"Characters\\Head\\EarsHuman.dds\0"),
        (b"FNAM", b""),
        (b"INDX", &0u32.to_le_bytes()),
        (b"MODL", b"Characters\\Head\\HeadFemale.NIF\0"),
        (b"ICON", b"Characters\\Female\\HeadHumanOld.dds\0"),
        (b"NAM1", b""),
        (b"MNAM", b""),
        (b"INDX", &0u32.to_le_bytes()),
        (b"MODL", b"characters\\_Male\\UpperBody.nif\0"),
        (b"ICON", b"Characters\\Male\\UpperBodyMale.dds\0"),
        (b"HNAM", &0u32.to_le_bytes()),
        (b"ENAM", &0u32.to_le_bytes()),
        (b"MNAM", b""),
        (b"FGGS", &floats(&[1.0, 2.0])),
        (b"FGGA", &floats(&[3.0])),
        (b"FGTS", &floats(&[4.0])),
        (b"FNAM", b""),
        (b"FGGS", &floats(&[5.0])),
        (b"FGGA", &floats(&[6.0])),
        (b"FGTS", &floats(&[7.0])),
    ]))
    .expect("race");

    assert_eq!(
        race.male_head_parts[0].texture.as_deref(),
        Some("Characters\\Male\\HeadHumanOld.dds")
    );
    assert_eq!(race.male_head_parts[1].model, None);
    assert_eq!(
        race.male_head_parts[1].texture.as_deref(),
        Some("Characters\\Head\\EarsHuman.dds")
    );
    assert_eq!(
        race.female_head_parts[0].texture.as_deref(),
        Some("Characters\\Female\\HeadHumanOld.dds")
    );
    assert_eq!(race.male_facegen.symmetric_shape, [1.0, 2.0]);
    assert_eq!(race.male_facegen.asymmetric_shape, [3.0]);
    assert_eq!(race.female_facegen.symmetric_texture, [7.0]);
    assert_eq!(race.male_body_parts.len(), 1);
}

/// Serializes floats as little-endian FaceGen coordinate payload bytes.
fn floats(values: &[f32]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(values.len() * 4);

    for value in values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }

    bytes
}

#[test]
fn rejects_odd_sized_facegen_coordinate_payloads() {
    let error = ActorBase::decode(fields([(b"FGGS", &[0u8; 6])])).expect_err("short fggs");

    assert!(matches!(error, DataError::WrongSize { expected: 4, .. }));
}
