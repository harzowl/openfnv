//! Synthetic and retail tests for the typed record decoders.

use openfnv_core::FormId;
use openfnv_formats_esm::{Plugin, RecordFlags, RecordInfo, Signature};

use crate::{Cell, DataError, RecordKind, Reference, Static, StaticCollection, Worldspace};

fn sig(value: &[u8; 4]) -> Signature {
    Signature::new(*value)
}

fn field<'a>(signature: &[u8; 4], data: &'a [u8]) -> (Signature, &'a [u8]) {
    (sig(signature), data)
}

fn fields<'a, const N: usize>(values: [(&[u8; 4], &'a [u8]); N]) -> Vec<(Signature, &'a [u8])> {
    values
        .into_iter()
        .map(|(signature, data)| field(signature, data))
        .collect()
}

fn transform() -> Vec<u8> {
    let mut data = Vec::new();

    for value in [1.0f32, 2.0, 3.0, 10.0, 20.0, 30.0] {
        data.extend_from_slice(&value.to_le_bytes());
    }

    data
}

fn xesp(parent: u32, flags: u8) -> Vec<u8> {
    let mut data = Vec::new();
    data.extend_from_slice(&parent.to_le_bytes());
    data.extend_from_slice(&[flags, 0, 0, 0]);

    data
}

#[test]
fn decodes_a_static() {
    let stat = Static::decode(fields([
        (b"EDID", b"Rock01\0"),
        (b"MODL", b"meshes\\rocks\\rock01.nif\0"),
        (b"OBND", &[0u8; 12]),
    ]))
    .expect("static");

    assert_eq!(stat.editor_id.as_deref(), Some("Rock01"));
    assert_eq!(stat.model.as_deref(), Some("meshes\\rocks\\rock01.nif"));
}

#[test]
fn rejects_invalid_static_text() {
    let error = Static::decode(fields([(b"EDID", b"\xff\0")])).expect_err("invalid text");

    assert!(matches!(error, DataError::InvalidText { .. }));
}

#[test]
fn decodes_a_worldspace() {
    let world = Worldspace::decode(fields([
        (b"EDID", b"WastelandNV\0"),
        (b"FULL", b"Mojave Wasteland\0"),
        (b"DATA", &[0x01]),
    ]))
    .expect("worldspace");

    assert_eq!(world.named.editor_id.as_deref(), Some("WastelandNV"));
    assert_eq!(world.named.name.as_deref(), Some("Mojave Wasteland"));
    assert_eq!(world.named.flags, 1);
}

#[test]
fn reads_four_byte_worldspace_flags() {
    let flags = 0x0000_0002u32.to_le_bytes();
    let world = Worldspace::decode(fields([(b"DATA", &flags)])).expect("worldspace");

    assert_eq!(world.named.flags, 2);
}

#[test]
fn decodes_a_cell_grid() {
    let mut xclc = Vec::new();
    xclc.extend_from_slice(&(-3i32).to_le_bytes());
    xclc.extend_from_slice(&7i32.to_le_bytes());
    xclc.extend_from_slice(&0u32.to_le_bytes());

    let cell = Cell::decode(fields([
        (b"EDID", b"Goodsprings\0"),
        (b"FULL", b"Goodsprings\0"),
        (b"DATA", &[0x02]),
        (b"XCLC", &xclc),
    ]))
    .expect("cell");

    assert_eq!(cell.named.editor_id.as_deref(), Some("Goodsprings"));
    assert_eq!(cell.named.name.as_deref(), Some("Goodsprings"));
    assert_eq!(cell.named.flags, 2);
    assert_eq!(cell.grid, Some(crate::CellGrid { x: -3, y: 7 }));
}

#[test]
fn decodes_a_cell_region_list() {
    let mut xclr = Vec::new();
    xclr.extend_from_slice(&0x0001_2345u32.to_le_bytes());
    xclr.extend_from_slice(&0x0006_789au32.to_le_bytes());

    let cell = Cell::decode(fields([(b"XCLR", &xclr)])).expect("cell");

    assert_eq!(
        cell.regions,
        [FormId::from_raw(0x0001_2345), FormId::from_raw(0x0006_789a),]
    );
}

#[test]
fn rejects_a_misaligned_cell_region_list() {
    let error = Cell::decode(fields([(b"XCLR", &[0u8; 5])])).expect_err("region list");

    assert!(matches!(error, DataError::WrongSize { expected: 4, .. }));
}

#[test]
fn accepts_an_eight_byte_cell_grid() {
    let mut xclc = Vec::new();
    xclc.extend_from_slice(&4i32.to_le_bytes());
    xclc.extend_from_slice(&5i32.to_le_bytes());

    let cell = Cell::decode(fields([(b"XCLC", &xclc)])).expect("cell");

    assert_eq!(cell.grid, Some(crate::CellGrid { x: 4, y: 5 }));
}

#[test]
fn rejects_a_short_cell_grid() {
    let error = Cell::decode(fields([(b"XCLC", &[0u8; 4])])).expect_err("short grid");

    assert!(matches!(error, DataError::WrongSize { expected: 8, .. }));
}

#[test]
fn decodes_a_reference() {
    let base = 0x0000_0800u32.to_le_bytes();
    let scale = 2.0f32.to_le_bytes();
    let data = transform();
    let reference = Reference::decode(
        RecordFlags::from_raw(0),
        fields([
            (b"EDID", b"RockRef\0"),
            (b"NAME", &base),
            (b"DATA", &data),
            (b"XSCL", &scale),
        ]),
    )
    .expect("reference");

    assert_eq!(reference.editor_id.as_deref(), Some("RockRef"));
    assert_eq!(reference.base.raw(), 0x0000_0800);
    assert_eq!(
        reference.transform.position,
        crate::Vector3 {
            x: 1.0,
            y: 2.0,
            z: 3.0
        }
    );
    assert_eq!(
        reference.transform.rotation,
        crate::Rotation::new(10.0, 20.0, 30.0)
    );
    assert_eq!(reference.scale, 2.0);
}

#[test]
fn reference_scale_defaults_to_one() {
    let base = 0x0000_0800u32.to_le_bytes();
    let data = transform();
    let reference = Reference::decode(
        RecordFlags::from_raw(0),
        fields([(b"NAME", &base), (b"DATA", &data)]),
    )
    .expect("reference");

    assert_eq!(reference.scale, 1.0);
}

#[test]
fn reference_requires_base_and_transform() {
    let base = 0x0000_0800u32.to_le_bytes();
    let data = transform();

    assert!(matches!(
        Reference::decode(RecordFlags::from_raw(0), fields([(b"DATA", &data)])),
        Err(DataError::MissingBase)
    ));
    assert!(matches!(
        Reference::decode(RecordFlags::from_raw(0), fields([(b"NAME", &base)])),
        Err(DataError::MissingTransform)
    ));
}

#[test]
fn decodes_reference_enable_state() {
    let base = 0x900u32.to_le_bytes();
    let data = transform();

    for (flags, xesp_flags, opposite) in [(0x800, 0x01, true), (0, 0x02, false)] {
        let xesp = xesp(0x801, xesp_flags);
        let reference = Reference::decode(
            RecordFlags::from_raw(flags),
            fields([(b"NAME", &base), (b"DATA", &data), (b"XESP", &xesp)]),
        )
        .expect("reference");
        let parent = reference.enable_parent.expect("enable parent");

        assert_eq!(reference.initially_disabled, flags != 0);
        assert_eq!(parent.parent, FormId::from_raw(0x801));
        assert_eq!(parent.opposite, opposite);
    }
}

#[test]
fn rejects_a_short_enable_parent() {
    let base = 0x900u32.to_le_bytes();
    let data = transform();

    assert!(matches!(
        Reference::decode(
            RecordFlags::from_raw(0),
            fields([(b"NAME", &base), (b"DATA", &data), (b"XESP", &[0u8; 4]),]),
        ),
        Err(DataError::WrongSize { expected: 5, .. })
    ));
}

#[test]
fn maps_supported_record_signatures() {
    assert_eq!(
        RecordKind::from_signature(sig(b"STAT")),
        Some(RecordKind::Static)
    );
    assert_eq!(
        RecordKind::from_signature(sig(b"SCOL")),
        Some(RecordKind::StaticCollection)
    );
    assert_eq!(
        RecordKind::from_signature(sig(b"MSTT")),
        Some(RecordKind::Static)
    );
    assert_eq!(
        RecordKind::from_signature(sig(b"WRLD")),
        Some(RecordKind::Worldspace)
    );
    assert_eq!(
        RecordKind::from_signature(sig(b"CELL")),
        Some(RecordKind::Cell)
    );
    assert_eq!(
        RecordKind::from_signature(sig(b"REFR")),
        Some(RecordKind::Reference)
    );
    assert_eq!(
        RecordKind::from_signature(sig(b"LTEX")),
        Some(RecordKind::LandTexture)
    );
    assert_eq!(
        RecordKind::from_signature(sig(b"TXST")),
        Some(RecordKind::TextureSet)
    );
    assert_eq!(RecordKind::from_signature(sig(b"NPC_")), None);
    assert_eq!(RecordKind::Cell.signature(), Some(sig(b"CELL")));
}

fn first_record(plugin: &Plugin, signature: &[u8; 4]) -> RecordInfo {
    let signature = sig(signature);

    plugin
        .records()
        .iter()
        .find(|record| record.signature == signature)
        .copied()
        .expect("record")
}

#[test]
fn decodes_first_cell_records_from_the_retail_plugin() {
    let Some(path) = openfnv_test_support::game_data_file("FalloutNV.esm") else {
        return;
    };
    let plugin = Plugin::open(&path).expect("open FalloutNV.esm");

    let stat = first_record(&plugin, b"STAT");
    let subrecords = plugin.subrecords(&stat).expect("static subrecords");
    let stat = Static::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )
    .expect("static");

    assert!(stat.model.is_some());

    let world = first_record(&plugin, b"WRLD");
    let subrecords = plugin.subrecords(&world).expect("worldspace subrecords");
    let world = Worldspace::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )
    .expect("worldspace");

    assert!(world.named.editor_id.as_deref().is_some());

    let cell = first_record(&plugin, b"CELL");
    let subrecords = plugin.subrecords(&cell).expect("cell subrecords");
    let cell = Cell::decode(
        subrecords
            .iter()
            .map(|item| (item.signature(), item.data())),
    )
    .expect("cell");

    assert!(cell.named.editor_id.as_deref().is_some() || cell.named.name.as_deref().is_some());

    let reference = plugin
        .records()
        .iter()
        .filter(|record| record.signature == sig(b"REFR") && !record.flags.is_deleted())
        .find_map(|record| {
            let subrecords = plugin.subrecords(record).ok()?;

            Reference::decode(
                record.flags,
                subrecords
                    .iter()
                    .map(|item| (item.signature(), item.data())),
            )
            .ok()
        })
        .expect("decodable reference");

    assert_ne!(reference.base.raw(), 0);
    assert!(reference.scale > 0.0);
}

mod image_space;
mod landscape;
pub(crate) mod list;
mod rotation;
mod textures;
mod weather;

#[test]
fn decodes_a_static_collection_with_every_placement() {
    let mut first = Vec::new();

    for value in [
        1.0f32, 2.0, 3.0, 0.1, 0.2, 0.3, 2.0, 4.0, 5.0, 6.0, 0.4, 0.5, 0.6, 3.0,
    ] {
        first.extend_from_slice(&value.to_le_bytes());
    }

    let mut second = Vec::new();

    for value in [7.0f32, 8.0, 9.0, 0.7, 0.8, 0.9] {
        second.extend_from_slice(&value.to_le_bytes());
    }

    let first_base = 0x800u32.to_le_bytes();
    let second_base = 0x801u32.to_le_bytes();
    let collection = StaticCollection::decode(fields([
        (b"EDID", b"SCOLTest\0"),
        (b"ONAM", &first_base),
        (b"DATA", &first),
        (b"ONAM", &second_base),
        (b"DATA", &second),
    ]))
    .expect("collection");

    assert_eq!(collection.editor_id.as_deref(), Some("SCOLTest"));
    assert_eq!(collection.parts.len(), 2);
    assert_eq!(collection.parts[0].base, FormId::from_raw(0x800));
    assert_eq!(collection.parts[0].placements.len(), 2);
    assert_eq!(collection.parts[0].placements[1].transform.position.x, 4.0);
    assert_eq!(collection.parts[0].placements[1].scale, 3.0);
    assert_eq!(collection.parts[1].base, FormId::from_raw(0x801));
    assert_eq!(collection.parts[1].placements.len(), 1);
    assert_eq!(collection.parts[1].placements[0].transform.position.z, 9.0);
    assert_eq!(collection.parts[1].placements[0].scale, 1.0);
}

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
    let mut lighting = Vec::new();
    lighting.extend_from_slice(&[10, 20, 30, 0]);
    lighting.extend_from_slice(&[40, 50, 60, 0]);
    lighting.extend_from_slice(&[70, 80, 90, 0]);
    lighting.extend_from_slice(&100.0f32.to_le_bytes());
    lighting.extend_from_slice(&200.0f32.to_le_bytes());
    lighting.extend_from_slice(&0x1234u32.to_le_bytes());
    lighting.extend_from_slice(&0x5678u32.to_le_bytes());
    lighting.extend_from_slice(&0.5f32.to_le_bytes());
    lighting.extend_from_slice(&300.0f32.to_le_bytes());
    lighting.extend_from_slice(&1.2f32.to_le_bytes());
    lighting.extend_from_slice(&0u32.to_le_bytes());

    let cell = Cell::decode(fields([(b"XCLL", &lighting)])).expect("cell");
    let lighting = cell.lighting.expect("lighting");

    assert_eq!(lighting.ambient.to_array(), [10, 20, 30, 0]);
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

#[test]
fn decodes_worldspace_image_space_parent_and_flags() {
    let image_space = 0x0008_809du32.to_le_bytes();
    let parent = 0x000d_a726u32.to_le_bytes();
    let parent_flags = 0x0020u16.to_le_bytes();
    let world = Worldspace::decode(fields([
        (b"INAM", &image_space),
        (b"WNAM", &parent),
        (b"PNAM", &parent_flags),
    ]))
    .expect("worldspace");

    assert_eq!(world.image_space, Some(FormId::from_raw(0x0008_809d)));
    assert_eq!(world.parent, Some(FormId::from_raw(0x000d_a726)));
    assert_eq!(world.parent_use_flags, 0x20);

    let default_flags = Worldspace::decode(fields([(b"WNAM", &parent)])).expect("worldspace");
    assert_eq!(default_flags.parent_use_flags, u16::MAX);
}

#[test]
fn decodes_a_cell_image_space() {
    let image_space = 0x0008_809du32.to_le_bytes();
    let cell = Cell::decode(fields([(b"XCIM", &image_space)])).expect("cell");

    assert_eq!(cell.image_space, Some(FormId::from_raw(0x0008_809d)));
}
