use std::path::PathBuf;

use openfnv_test_support::zlib_compress;
use tempfile::TempDir;

use crate::form_id::{FormId, LoadOrder};
use crate::group::{GroupKind, GroupLabel};
use crate::plugin::{Plugin, PluginHeader, RecordInfo};
use crate::signature::{RecordFlags, Signature};
use crate::synthetic::{HeaderSpec, group, header, record, sub, xxxx};

fn signature(value: &[u8; 4]) -> Signature {
    Signature::new(*value)
}

fn flags(raw: u32) -> RecordFlags {
    RecordFlags::from_raw(raw)
}

fn form(raw: u32) -> FormId {
    FormId::from_raw(raw)
}

fn open(name: &str, bytes: Vec<u8>) -> (TempDir, Plugin) {
    let (dir, path) = openfnv_test_support::write_temp(name, &bytes);
    let plugin = Plugin::open(&path).expect("open plugin");
    (dir, plugin)
}

fn spec(flags_raw: u32) -> HeaderSpec {
    HeaderSpec {
        flags: flags(flags_raw),
        version: 1.34,
        record_count: 0,
        next_object_id: 0,
        form_version: 2,
        masters: Vec::new(),
        author: None,
        description: None,
    }
}

fn hdr(flags_raw: u32, record_count: u32, next_object_id: u32) -> Vec<u8> {
    let mut value = spec(flags_raw);
    value.record_count = record_count;
    value.next_object_id = next_object_id;
    header(value)
}

fn open_header(value: HeaderSpec) -> (TempDir, Plugin) {
    open("test.esp", header(value))
}

fn open_body(body: Vec<u8>) -> (TempDir, Plugin) {
    open("test.esp", [hdr(0, 0, 0), body].concat())
}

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

fn assert_retail_header(header: &PluginHeader) {
    assert!((header.version - 1.34).abs() < 1e-5);
    assert_eq!(header.record_count, 542_016);
    assert_eq!(header.next_object_id, 0xff17_ba48);
    assert_eq!(header.form_version, 2);
    assert_eq!(header.author.as_deref(), Some("ipely"));
    assert!(header.masters.is_empty());
    assert!(header.is_master());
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
fn header_parses_masters() {
    let value = HeaderSpec {
        record_count: 2,
        next_object_id: 16,
        masters: vec!["FalloutNV.esm".to_string(), "DeadMoney.esm".to_string()],
        description: Some("test".to_string()),
        ..spec(0)
    };
    let (_dir, plugin) = open_header(value);
    let header = plugin.header();

    assert_eq!(header.masters, ["FalloutNV.esm", "DeadMoney.esm"]);
    assert_eq!(header.description.as_deref(), Some("test"));
    assert!(!header.is_master());
}

#[test]
fn rejects_bad_headers() {
    let good = hdr(0, 0, 0);
    let mut bad_signature = good.clone();
    bad_signature[0] = b'X';

    let compressed = hdr(0x40000, 0, 0);
    let localized = hdr(0x80, 0, 0);

    assert!(Plugin::from_bytes("bad.esp", bad_signature).is_err());
    assert!(Plugin::from_bytes("compressed.esp", compressed).is_err());
    assert!(Plugin::from_bytes("localized.esp", localized).is_err());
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
    assert_eq!(plugin.groups()[1].depth, 1);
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

    assert!(Plugin::from_bytes("record.esp", record_overrun).is_err());
    assert!(Plugin::from_bytes("group.esp", group_overrun).is_err());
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

#[test]
fn resolves_masters_and_self() {
    let order = LoadOrder::new(vec![
        "FalloutNV.esm".to_string(),
        "DeadMoney.esm".to_string(),
    ])
    .expect("load order");
    let value = HeaderSpec {
        record_count: 1,
        next_object_id: 16,
        masters: vec!["FalloutNV.esm".to_string()],
        ..spec(0)
    };
    let plugin = Plugin::from_bytes("DeadMoney.esm", header(value)).expect("plugin");

    assert_eq!(
        plugin
            .resolve(&order, form(0x0000_0800))
            .expect("master")
            .plugin_index(),
        0
    );
    assert_eq!(
        plugin
            .resolve(&order, form(0x0100_0800))
            .expect("self")
            .plugin_index(),
        1
    );
}

#[test]
fn rejects_missing_masters_and_out_of_range_ids() {
    let order = LoadOrder::new(vec!["DeadMoney.esm".to_string()]).expect("load order");
    let value = HeaderSpec {
        next_object_id: 16,
        masters: vec!["Missing.esm".to_string()],
        ..spec(0)
    };
    let plugin = Plugin::from_bytes("DeadMoney.esm", header(value)).expect("plugin");

    assert!(plugin.resolve(&order, form(0x0200_0800)).is_err());
    assert!(plugin.resolve(&order, form(0x0000_0800)).is_err());
}

#[test]
fn rejects_duplicate_and_oversized_load_orders() {
    assert!(LoadOrder::new(vec!["a.esp".to_string(), "A.ESP".to_string()]).is_err());

    let names = (0..256).map(|index| format!("{index}.esp")).collect();

    assert!(LoadOrder::new(names).is_err());
}

fn retail_plugin() -> Option<Plugin> {
    let data_dir = std::env::var_os("OPENFNV_GAME_DATA_DIR")?;
    let path = PathBuf::from(data_dir).join("FalloutNV.esm");

    if !path.is_file() {
        return None;
    }

    Some(Plugin::open(&path).expect("open FalloutNV.esm"))
}

#[test]
#[ignore = "reads every compressed record in the retail plugin"]
fn retail_compressed_record_audit() {
    let Some(plugin) = retail_plugin() else {
        return;
    };
    let mut inflated = 0;
    let mut rejected = Vec::new();

    for info in plugin.records() {
        if info.flags.is_compressed() {
            match plugin.record_data(info) {
                Ok(_) => inflated += 1,
                Err(_) => rejected.push(info),
            }
        }
    }

    assert_eq!(inflated, 33_178);
    assert_eq!(rejected.len(), 1);
    assert_eq!(rejected[0].signature, signature(b"LAND"));
}

#[test]
fn real_plugin_when_available() {
    let Some(plugin) = retail_plugin() else {
        return;
    };

    assert_retail_header(plugin.header());
    assert!(!plugin.groups().is_empty());
    assert!(!plugin.records().is_empty());
    assert_eq!(
        plugin.records().len() + plugin.groups().len(),
        usize::try_from(plugin.header().record_count).expect("record count")
    );

    let compressed = plugin
        .records()
        .iter()
        .find(|record| record.flags.is_compressed());

    if let Some(info) = compressed {
        assert!(!plugin.record_data(info).expect("decompress").is_empty());
    }
}
