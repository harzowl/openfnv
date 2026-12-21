//! Container tests: header, records, groups, subrecords and compression.

use openfnv_test_support::zlib_compress;

use super::synthetic::{group, record, sub, xxxx};
use crate::error::EsmError;
use crate::plugin::RecordInfo;
use crate::record::group::{GroupKind, GroupLabel};

use super::*;

fn stat(id: u32, data: Vec<u8>) -> Vec<u8> {
    record(signature(b"STAT"), flags(0), form(id), 15, data)
}

fn open_stat(data: Vec<u8>, flags_raw: u32) -> (TempDir, Plugin, RecordInfo) {
    let record = record(
        signature(b"STAT"),
        flags(flags_raw),
        form(0x0100_0800),
        15,
        data,
    );
    let (dir, plugin) = open("test.esp", [hdr(0, 0, 0), record].concat());
    let info = entry(&plugin, 0x0100_0800);

    (dir, plugin, info)
}

fn entry(plugin: &Plugin, raw: u32) -> RecordInfo {
    plugin.record_info(form(raw)).expect("record")
}

fn record_data(plugin: &Plugin, info: &RecordInfo) -> Vec<u8> {
    plugin.record_data(info).expect("record data").into_owned()
}

#[test]
fn header_matches_the_retail_values() {
    let value = HeaderSpec {
        record_count: 542_016,
        next_object_id: 0xff17_ba48,
        author: Some("ipely".to_string()),
        ..spec(1)
    };
    let (_dir, plugin) = open_header(value);

    assert_retail_header(plugin.header());
}

#[test]
fn rejects_plugins_newer_than_the_engine() {
    let mut newer = spec(0);
    newer.version = 1.35;

    let at_limit = spec(0);

    assert!(matches!(
        Plugin::builder()
            .name("newer.esp")
            .bytes(header(newer))
            .build(),
        Err(EsmError::VersionTooHigh { .. })
    ));
    assert!(
        Plugin::builder()
            .name("limit.esp")
            .bytes(header(at_limit))
            .build()
            .is_ok()
    );
}

#[test]
fn header_parses_masters() {
    let value = HeaderSpec {
        record_count: 2,
        next_object_id: 16,
        masters: vec![
            ("FalloutNV.esm".to_string(), 246_000_000),
            ("DeadMoney.esm".to_string(), 30_000_000),
        ],
        description: Some("test".to_string()),
        ..spec(0)
    };
    let (_dir, plugin) = open_header(value);
    let header = plugin.header();

    assert_eq!(
        header.master_names().collect::<Vec<_>>(),
        ["FalloutNV.esm", "DeadMoney.esm"]
    );
    assert_eq!(header.masters[0].size(), 246_000_000);
    assert_eq!(header.masters[1].size(), 30_000_000);
    assert_eq!(header.description.as_deref(), Some("test"));
    assert!(!header.is_master());
}

#[test]
fn rejects_master_data_without_a_master() {
    let data = sub(signature(b"DATA"), &0u64.to_le_bytes());
    let bytes = record(signature(b"TES4"), flags(0), form(0), 2, data);

    assert!(matches!(
        Plugin::builder().name("bad.esp").bytes(bytes).build(),
        Err(EsmError::MasterDataWithoutMaster { .. })
    ));
}

#[test]
fn rejects_bad_headers() {
    let good = hdr(0, 0, 0);
    let mut bad_signature = good.clone();
    bad_signature[0] = b'X';

    let compressed = hdr(0x40000, 0, 0);
    let localized = hdr(0x80, 0, 0);

    assert!(
        Plugin::builder()
            .name("bad.esp")
            .bytes(bad_signature)
            .build()
            .is_err()
    );
    assert!(
        Plugin::builder()
            .name("compressed.esp")
            .bytes(compressed)
            .build()
            .is_err()
    );
    assert!(
        Plugin::builder()
            .name("localized.esp")
            .bytes(localized)
            .build()
            .is_err()
    );
}

#[test]
fn indexes_records_and_groups() {
    let cell = record(
        signature(b"CELL"),
        flags(0),
        form(0x0100_0a00),
        15,
        Vec::new(),
    );
    let grouped = group(0, u32::from_le_bytes(*b"CELL"), cell);
    let body = [stat(0x0100_0800, Vec::new()), grouped].concat();
    let (_dir, plugin) = open_body(body);

    assert_eq!(plugin.records().len(), 2);
    assert_eq!(plugin.groups().len(), 1);
    assert_eq!(plugin.groups()[0].kind, GroupKind::TopLevel);
    assert_eq!(
        plugin.groups()[0].label,
        GroupLabel::Signature {
            signature: signature(b"CELL")
        }
    );
    assert_eq!(plugin.records()[0].group, None);
    assert_eq!(plugin.records()[1].group, Some(0));
    assert_eq!(entry(&plugin, 0x0100_0800).signature, signature(b"STAT"));
    assert_eq!(entry(&plugin, 0x0100_0a00).group, Some(0));
}

#[test]
fn indexes_nested_groups() {
    let inner = group(
        1,
        0x0100_0a00,
        record(
            signature(b"CELL"),
            flags(0),
            form(0x0100_0a00),
            15,
            Vec::new(),
        ),
    );
    let outer = group(0, u32::from_le_bytes(*b"WRLD"), inner);
    let (_dir, plugin) = open_body(outer);

    assert_eq!(plugin.groups().len(), 2);
    assert_eq!(plugin.groups()[1].location.depth, 1);
    assert_eq!(plugin.groups()[1].parent, Some(0));
    assert_eq!(plugin.groups()[1].kind, GroupKind::WorldChildren);
    assert_eq!(
        plugin.groups()[1].label,
        GroupLabel::FormId {
            form_id: form(0x0100_0a00)
        }
    );
    assert_eq!(plugin.records()[0].group, Some(1));
}

#[test]
fn decodes_exterior_grid_labels() {
    let groups = [
        group(4, 0x0001_0000, Vec::new()),
        group(5, 0xffff_ffff, Vec::new()),
        group(4, 0x0000_ffff, Vec::new()),
        group(4, 0xfffe_0000, Vec::new()),
    ];
    let (_dir, plugin) = open_body(groups.concat());

    assert_eq!(plugin.groups()[0].label, GroupLabel::Grid { x: 1, y: 0 });
    assert_eq!(plugin.groups()[1].label, GroupLabel::Grid { x: -1, y: -1 });
    assert_eq!(plugin.groups()[2].label, GroupLabel::Grid { x: 0, y: -1 });
    assert_eq!(plugin.groups()[3].label, GroupLabel::Grid { x: -2, y: 0 });
}

#[test]
fn rejects_group_and_record_overruns() {
    let record = stat(0x0100_0800, Vec::new());
    let group = group(0, 0, record);
    let group_size = group.len();
    let bytes = [hdr(0, 0, 0), group].concat();
    let group_offset = bytes.len() - group_size;
    let record_offset = group_offset + 24;
    let mut record_overrun = bytes.clone();
    record_overrun[record_offset + 4..record_offset + 8].copy_from_slice(&u32::MAX.to_le_bytes());

    let mut group_overrun = bytes.clone();
    group_overrun[group_offset + 4..group_offset + 8].copy_from_slice(&u32::MAX.to_le_bytes());

    assert!(
        Plugin::builder()
            .name("record.esp")
            .bytes(record_overrun)
            .build()
            .is_err()
    );
    assert!(
        Plugin::builder()
            .name("group.esp")
            .bytes(group_overrun)
            .build()
            .is_err()
    );
}

#[test]
fn parses_subrecords_and_extended_sizes() {
    let mut data = sub(signature(b"EDID"), b"Rock\0");
    data.extend_from_slice(&sub(signature(b"FULL"), &[]));
    data.extend_from_slice(&xxxx(signature(b"DATA"), &[0xAB; 70_000]));

    let (_dir, plugin, info) = open_stat(data, 0);
    let subs = plugin.subrecords(&info).expect("subrecords");

    assert_eq!(subs[0].signature(), signature(b"EDID"));
    assert_eq!(subs[0].data(), b"Rock\0");
    assert_eq!(subs[1].signature(), signature(b"FULL"));
    assert!(subs[1].data().is_empty());
    assert_eq!(subs[2].signature(), signature(b"DATA"));
    assert_eq!(subs[2].data().len(), 70_000);
}

#[test]
fn rejects_truncated_subrecords() {
    let mut data = sub(signature(b"EDID"), b"Rock\0");
    data.truncate(4);

    let (_dir, plugin, info) = open_stat(data, 0);

    assert!(plugin.subrecords(&info).is_err());
}

#[test]
fn decompresses_records() {
    let payload = sub(signature(b"EDID"), b"Compressed\0");
    let block = zlib_compress(&payload);
    let (_dir, plugin, info) = open_stat(block, 0x40000);

    assert_eq!(record_data(&plugin, &info), payload);
    assert_eq!(plugin.subrecords(&info).expect("subrecords").len(), 1);
}

#[test]
fn rejects_bad_compression_size() {
    let payload = sub(signature(b"EDID"), b"Compressed\0");
    let mut block = zlib_compress(&payload);
    block[0] ^= 0x01;

    let (_dir, plugin, info) = open_stat(block, 0x40000);

    assert!(plugin.record_data(&info).is_err());
}
