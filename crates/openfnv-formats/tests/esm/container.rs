use openfnv_formats::FormId;
use openfnv_formats::esm::{
    FormatError, Group, GroupKind, GroupLabel, Plugin, Record, RecordFlags, Signature, Static,
};

use crate::support as builder;

#[test]
fn reads_a_minimal_header() {
    let bytes = builder::header(1.34, RecordFlags::MASTER, &[], &[]);
    let plugin = Plugin::open("Base.esm", bytes).expect("header should parse");

    assert_eq!(plugin.name(), "Base.esm");
    assert_eq!(plugin.header().version, 1.34);
    assert!(plugin.header().is_master());
    assert!(plugin.header().masters.is_empty());
    assert!(plugin.groups().is_empty());
}

#[test]
fn walks_nested_groups() {
    let plugin = nested_plugin();
    let worldspace = find_group(&plugin, GroupKind::WorldChildren);

    assert_eq!(plugin.groups().len(), 5);
    assert_eq!(plugin.groups()[0].kind, GroupKind::TopLevel);
    assert_eq!(
        plugin.groups()[0].label,
        GroupLabel::Signature {
            signature: Signature::WRLD
        }
    );
    assert_eq!(plugin.groups()[1].parent, Some(0));
    assert_eq!(plugin.groups()[2].kind, GroupKind::ExteriorCellBlock);
    assert_eq!(plugin.groups()[3].label, GroupLabel::Grid { x: -18, y: 0 });
    assert_eq!(
        worldspace.label,
        GroupLabel::FormId {
            form_id: FormId::from_raw(0x0001_0000)
        }
    );
    assert!(matches!(
        plugin.record(FormId::from_raw(0x0001_0000)),
        Ok(Some(Record::Worldspace { .. }))
    ));
    assert!(matches!(
        plugin.record(FormId::from_raw(0x0002_0000)),
        Ok(Some(Record::Cell { .. }))
    ));
}

#[test]
fn inflates_a_compressed_record() {
    let form_id = 0x0003_0000;
    let uncompressed = builder::sub(*b"MODL", b"meshes\\rock.nif\0");
    let data = builder::compressed_data(&uncompressed);
    let plugin = compressed_stat_plugin(form_id, &data);

    assert_rock_model(&plugin, form_id);
}

#[test]
fn accepts_a_damaged_adler_checksum() {
    let form_id = 0x0030_0000;
    let uncompressed = builder::sub(*b"MODL", b"meshes\\rock.nif\0");
    let mut data = builder::compressed_data(&uncompressed);

    if let Some(last) = data.last_mut() {
        *last ^= 0xFF;
    }

    let plugin = compressed_stat_plugin(form_id, &data);

    assert_rock_model(&plugin, form_id);
}

#[test]
fn reads_an_extended_subrecord_size() {
    let form_id = 0x0004_0000;
    let mut model = vec![b'A'; 70_000];
    model.push(0);

    let stat = builder::record(
        *b"STAT",
        0,
        form_id,
        &builder::extended_sub(*b"MODL", &model),
    );
    let bytes = builder::header(1.34, 0, &[], &stat);
    let plugin = Plugin::open("Base.esm", bytes).expect("XXXX should resolve");

    let stat = static_record(&plugin, form_id);

    assert_eq!(stat.model.as_ref().map(|text| text.len()), Some(70_000));
}

#[test]
fn skips_unknown_record_signatures() {
    let unknown = builder::record(*b"NOPE", 0, 0x0005_0000, &[]);
    let stat = builder::record(
        *b"STAT",
        0,
        0x0006_0000,
        &builder::sub(*b"MODL", b"meshes\\crate.nif\0"),
    );
    let group = builder::group(0, builder::label(*b"STAT"), &[unknown, stat].concat());
    let bytes = builder::header(1.34, 0, &[], &group);
    let plugin = Plugin::open("Base.esm", bytes).expect("index should skip NOPE");

    assert!(
        plugin
            .record(FormId::from_raw(0x0005_0000))
            .expect("lookup should not fail")
            .is_none()
    );
    assert!(matches!(
        plugin.record(FormId::from_raw(0x0006_0000)),
        Ok(Some(Record::Static { .. }))
    ));
}

#[test]
fn rejects_a_truncated_record() {
    let stat = builder::record(
        *b"STAT",
        0,
        0x0007_0000,
        &builder::sub(*b"MODL", b"meshes\\rock.nif\0"),
    );
    let mut bytes = builder::header(1.34, 0, &[], &stat);
    bytes.truncate(bytes.len() - 5);

    assert!(matches!(
        Plugin::open("Base.esm", bytes),
        Err(FormatError::RecordOverrun { .. })
    ));
}

#[test]
fn rejects_a_truncated_header() {
    let bytes = builder::header(1.34, 0, &[], &[]);

    assert!(matches!(
        Plugin::open("Base.esm", bytes[..10].to_vec()),
        Err(FormatError::UnexpectedEof { .. })
    ));
}

#[test]
fn rejects_a_group_that_overruns() {
    let bytes = bytes_with_group_size(1_000);

    assert!(matches!(
        Plugin::open("Base.esm", bytes),
        Err(FormatError::GroupOverrun { .. })
    ));
}

#[test]
fn rejects_a_group_smaller_than_its_header() {
    let bytes = bytes_with_group_size(10);

    assert!(matches!(
        Plugin::open("Base.esm", bytes),
        Err(FormatError::GroupTooSmall { .. })
    ));
}

#[test]
fn rejects_a_newer_plugin_version() {
    let bytes = builder::header(1.35, 0, &[], &[]);

    assert!(matches!(
        Plugin::open("Base.esm", bytes),
        Err(FormatError::UnsupportedVersion { .. })
    ));
}

#[test]
fn rejects_a_localized_plugin() {
    let bytes = builder::header(1.34, RecordFlags::LOCALIZED, &[], &[]);

    assert!(matches!(
        Plugin::open("Base.esm", bytes),
        Err(FormatError::UnsupportedLocalized)
    ));
}

/// Builds the worldspace-to-cell group path.
fn nested_plugin() -> Plugin {
    let worldspace_id = 0x0001_0000;
    let cell_id = 0x0002_0000;
    let worldspace = builder::record(
        *b"WRLD",
        0,
        worldspace_id,
        &builder::sub(*b"EDID", b"WastelandNV\0"),
    );
    let xclc = [
        (-18i32).to_le_bytes(),
        0i32.to_le_bytes(),
        0u32.to_le_bytes(),
    ]
    .concat();
    let cell = builder::record(*b"CELL", 0, cell_id, &builder::sub(*b"XCLC", &xclc));
    let cell_children = builder::group(6, cell_id, &[]);
    let sub_block = builder::group(
        5,
        builder::grid_label(-18, 0),
        &[cell, cell_children].concat(),
    );
    let block = builder::group(4, builder::grid_label(0, 0), &sub_block);
    let world_children = builder::group(1, worldspace_id, &block);
    let top = builder::group(
        0,
        builder::label(*b"WRLD"),
        &[worldspace, world_children].concat(),
    );

    Plugin::open("Base.esm", builder::header(1.34, 0, &[], &top))
        .expect("nested groups should parse")
}

/// Builds a plugin with one top-level group of a chosen size.
fn bytes_with_group_size(size: u32) -> Vec<u8> {
    let mut group = builder::group(0, builder::label(*b"STAT"), &[]);
    group[4..8].copy_from_slice(&size.to_le_bytes());

    builder::header(1.34, 0, &[], &group)
}

/// Asserts a STAT record points at the rock model.
fn assert_rock_model(plugin: &Plugin, form_id: u32) {
    let stat = static_record(plugin, form_id);

    assert_eq!(
        stat.model.as_ref().map(|text| text.as_str()),
        Some("meshes\\rock.nif")
    );
}

/// Builds a plugin holding one compressed STAT record.
fn compressed_stat_plugin(form_id: u32, data: &[u8]) -> Plugin {
    let record = builder::record(*b"STAT", RecordFlags::COMPRESSED, form_id, data);
    let bytes = builder::header(1.34, 0, &[], &record);

    Plugin::open("Base.esm", bytes).expect("compressed record should parse")
}

/// Looks up a STAT record.
fn static_record(plugin: &Plugin, form_id: u32) -> Static {
    let Record::Static { static_record } = plugin
        .record(FormId::from_raw(form_id))
        .expect("record should parse")
        .expect("record should exist")
    else {
        panic!("expected a STAT record");
    };

    static_record
}

/// Finds the first group of a kind.
fn find_group(plugin: &Plugin, kind: GroupKind) -> &Group {
    plugin
        .groups()
        .iter()
        .find(|group| group.kind == kind)
        .expect("expected group kind")
}
