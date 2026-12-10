//! Canonical dump tests.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use openfnv_formats::esm::Plugin;
use openfnv_parity::CanonicalDump;

fn sub(signature: [u8; 4], data: &[u8]) -> Vec<u8> {
    let mut header = [0u8; 6];
    header[..4].copy_from_slice(&signature);
    header[4..6].copy_from_slice(&(data.len() as u16).to_le_bytes());
    let mut bytes = Vec::from(header);
    bytes.extend_from_slice(data);
    bytes
}

fn record(signature: [u8; 4], flags: u32, form_id: u32, data: &[u8]) -> Vec<u8> {
    let mut header = [0u8; 24];
    header[..4].copy_from_slice(&signature);
    header[4..8].copy_from_slice(&(data.len() as u32).to_le_bytes());
    header[8..12].copy_from_slice(&flags.to_le_bytes());
    header[12..16].copy_from_slice(&form_id.to_le_bytes());
    header[20..22].copy_from_slice(&15u16.to_le_bytes());
    let mut bytes = Vec::from(header);
    bytes.extend_from_slice(data);
    bytes
}

fn group(kind: i32, label: u32, children: &[u8]) -> Vec<u8> {
    let size = 24 + children.len();
    let mut header = [0u8; 24];
    header[..4].copy_from_slice(b"GRUP");
    header[4..8].copy_from_slice(&(size as u32).to_le_bytes());
    header[8..12].copy_from_slice(&label.to_le_bytes());
    header[12..16].copy_from_slice(&kind.to_le_bytes());
    let mut bytes = Vec::from(header);
    bytes.extend_from_slice(children);
    bytes
}

fn plugin() -> Vec<u8> {
    let mut header_data = sub(
        *b"HEDR",
        &[
            1.34f32.to_le_bytes(),
            0u32.to_le_bytes(),
            0u32.to_le_bytes(),
        ]
        .concat(),
    );
    header_data.extend(sub(*b"MAST", b"FalloutNV.esm\\0"));
    let header = record(*b"TES4", 0, 0, &header_data);
    let weapon = record(
        *b"WEAP",
        0,
        0x100,
        &[
            sub(*b"EDID", b"WeapNV9mmPistol\\0"),
            sub(*b"DATA", &[1, 2, 3, 4]),
            sub(*b"ZZZZ", b"unknown"),
        ]
        .concat(),
    );
    let items = group(0, u32::from_le_bytes(*b"WEAP"), &weapon);

    [header, items].concat()
}

#[test]
fn a_plugin_dumps_groups_and_records_in_file_order() {
    let dump = CanonicalDump::read(&plugin()).expect("dump");

    assert_eq!(dump.groups.len(), 1);
    assert_eq!(dump.records.len(), 2);
    assert_eq!(&dump.records[0].signature, b"TES4");
    assert_eq!(&dump.records[1].signature, b"WEAP");
    assert_eq!(dump.records[1].form_id, 0x100);
    assert_eq!(dump.records[1].group, Some(0));
    assert_eq!(dump.records[1].subrecords.len(), 3);
    assert_eq!(&dump.records[1].subrecords[0].signature, b"EDID");
}

#[test]
fn a_one_byte_change_changes_the_digest() {
    let mut bytes = plugin();
    let digest = CanonicalDump::read(&bytes).expect("dump").digest();

    let last = bytes.len() - 1;
    bytes[last] ^= 0xFF;

    let changed = CanonicalDump::read(&bytes).expect("dump").digest();
    assert_ne!(digest, changed);
}

#[test]
fn a_truncated_plugin_is_rejected() {
    let bytes = plugin();

    assert!(CanonicalDump::read(&bytes[..20]).is_err());
}

#[test]
fn the_existing_plugin_reader_agrees_on_records_and_groups() {
    let bytes = plugin();
    let dump = CanonicalDump::read(&bytes).expect("dump");
    let plugin = Plugin::open("test.esm", bytes).expect("plugin");

    assert_eq!(dump.groups.len(), plugin.groups().len());
    assert_eq!(dump.records.len(), plugin.records().len() + 1);
    for (canonical, indexed) in dump.records[1..].iter().zip(plugin.records()) {
        assert_eq!(canonical.signature, indexed.signature.bytes());
        assert_eq!(canonical.form_id, indexed.form_id.raw());
    }
}

#[test]
fn signature_and_subrecord_counts_include_unknown_signatures() {
    let dump = CanonicalDump::read(&plugin()).expect("dump");
    let signatures = dump.signature_counts();
    let subrecords = dump.subrecord_signature_counts();

    assert_eq!(signatures.get(b"TES4"), Some(&1));
    assert_eq!(signatures.get(b"WEAP"), Some(&1));
    assert_eq!(subrecords.get(b"ZZZZ"), Some(&1));
}

#[test]
#[ignore = "requires a retail install via OPENFNV_GAME_DATA_DIR"]
fn retail_plugins_cover_the_canonical_signature_set() {
    let data = std::env::var_os("OPENFNV_GAME_DATA_DIR")
        .map(PathBuf::from)
        .expect("OPENFNV_GAME_DATA_DIR");
    let mut signatures = BTreeSet::new();
    let mut records = 0usize;

    for entry in fs::read_dir(data).expect("read data directory") {
        let path = entry.expect("entry").path();
        let is_plugin = path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                extension.eq_ignore_ascii_case("esm") || extension.eq_ignore_ascii_case("esp")
            });
        if !is_plugin {
            continue;
        }
        let bytes = fs::read(&path).expect("read plugin");
        let dump = CanonicalDump::read(&bytes).expect("canonical dump");
        records += dump.records.len().saturating_sub(1);
        signatures.extend(
            dump.signatures()
                .into_iter()
                .filter(|signature| signature != b"TES4"),
        );
    }

    assert_eq!(signatures.len(), 107);
    assert_eq!(records, 629_788);
}
