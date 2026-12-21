//! Allocation, count-limit, truncation and mutation tests for the ESM reader.

use openfnv_test_support::{write_temp, zlib_compress};

use super::synthetic::{group, header, record, sub};
use super::*;
use crate::error::EsmError;
use crate::plugin::RecordInfo;
use crate::record::compression::MAX_DECOMPRESSED_SIZE;

fn stat_record(form_id: u32, data: Vec<u8>) -> Vec<u8> {
    record(signature(b"STAT"), flags(0), form(form_id), 15, data)
}

fn parse_record(data: Vec<u8>, flags_raw: u32) -> (Plugin, RecordInfo) {
    let record = record(
        signature(b"STAT"),
        flags(flags_raw),
        form(0x0100_0800),
        15,
        data,
    );
    let plugin = Plugin::builder()
        .name("hardening.esp")
        .bytes([hdr(0, 0, 0), record].concat())
        .build()
        .expect("plugin");
    let info = plugin.record_info(form(0x0100_0800)).expect("record info");

    (plugin, info)
}

fn assert_subrecord_overrun(data: Vec<u8>) {
    let (plugin, info) = parse_record(data, 0);

    assert!(matches!(
        plugin.subrecords(&info),
        Err(EsmError::SubrecordOverrun { .. })
    ));
}

#[test]
fn open_header_rejects_an_oversized_declared_size_before_allocating() {
    let mut bytes = vec![0u8; 24];
    bytes[..4].copy_from_slice(b"TES4");
    bytes[4..8].copy_from_slice(&u32::MAX.to_le_bytes());

    let temp = write_temp("huge-header.esp", &bytes);
    let path = temp.path.clone();

    assert!(matches!(
        PluginHeader::open(&path),
        Err(EsmError::RecordOverrun {
            offset: 0,
            size: u32::MAX
        })
    ));

    let mut follows = spec(0);
    follows.author = Some("author".to_string());

    let valid = write_temp("valid-header.esp", &header(follows));
    let parsed = PluginHeader::open(&valid.path).expect("header");

    assert_eq!(parsed.author.as_deref(), Some("author"));
}

#[test]
fn rejects_group_and_record_counts_past_their_containers() {
    let prefix = hdr(0, 0, 0);
    let bytes = [prefix.clone(), stat_record(0x0100_0800, vec![1, 2, 3, 4])].concat();
    let mut short_record = bytes.clone();
    short_record.truncate(short_record.len() - 1);
    assert!(matches!(
        Plugin::builder()
            .name("short-record.esp")
            .bytes(short_record)
            .build(),
        Err(EsmError::RecordOverrun { .. })
    ));

    let mut oversized_record = bytes;
    let record_offset = prefix.len();
    oversized_record[record_offset + 4..record_offset + 8].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(matches!(
        Plugin::builder()
            .name("huge-record.esp")
            .bytes(oversized_record)
            .build(),
        Err(EsmError::RecordOverrun { .. })
    ));

    let nested = group(0, 0, stat_record(0x0100_0800, vec![1, 2, 3, 4]));
    let mut short_group = [prefix.clone(), nested].concat();
    short_group.truncate(short_group.len() - 1);
    assert!(matches!(
        Plugin::builder()
            .name("short-group.esp")
            .bytes(short_group)
            .build(),
        Err(EsmError::GroupOverrun { .. })
    ));

    let mut tiny_group = [prefix.clone(), group(0, 0, Vec::new())].concat();

    let group_offset = prefix.len();
    tiny_group[group_offset + 4..group_offset + 8].copy_from_slice(&4u32.to_le_bytes());
    assert!(matches!(
        Plugin::builder()
            .name("tiny-group.esp")
            .bytes(tiny_group)
            .build(),
        Err(EsmError::GroupTooSmall { .. })
    ));
}

#[test]
fn rejects_group_nesting_beyond_the_depth_limit() {
    let allowed = nest_groups(MAX_GROUP_DEPTH);
    assert!(
        Plugin::builder()
            .name("allowed.esp")
            .bytes([hdr(0, 0, 0), allowed].concat())
            .build()
            .is_ok()
    );

    let too_deep = nest_groups(MAX_GROUP_DEPTH + 1);
    assert!(matches!(
        Plugin::builder()
            .name("deep.esp")
            .bytes([hdr(0, 0, 0), too_deep].concat())
            .build(),
        Err(EsmError::NestingTooDeep { .. })
    ));
}

const MAX_GROUP_DEPTH: usize = 32;

fn nest_groups(depth: usize) -> Vec<u8> {
    let mut bytes = Vec::new();

    for _ in 0..depth {
        bytes = group(0, 0, bytes);
    }

    bytes
}

#[test]
fn rejects_oversized_subrecord_and_extended_sizes() {
    let mut data = Vec::new();
    data.extend_from_slice(b"EDID");
    data.extend_from_slice(&u16::MAX.to_le_bytes());
    assert_subrecord_overrun(data);

    let mut extended = sub(signature(b"XXXX"), &u32::MAX.to_le_bytes());
    extended.extend_from_slice(&sub(signature(b"DATA"), &[]));
    assert_subrecord_overrun(extended);
}

#[test]
fn rejects_compressed_sizes_above_the_decompression_limit() {
    let declared = u32::try_from(MAX_DECOMPRESSED_SIZE + 1).expect("limit fits");
    let mut data = declared.to_le_bytes().to_vec();
    data.extend_from_slice(b"not a zlib stream");

    let (plugin, info) = parse_record(data, 0x0004_0000);

    assert!(matches!(
        plugin.record_data(&info),
        Err(EsmError::DecompressedSizeMismatch { expected, .. }) if expected == declared
    ));
}

#[test]
fn round_trips_subrecords_of_varied_sizes() {
    let payload = sub(signature(b"EDID"), b"Round\0");
    let big = vec![0x5a; 70_000];
    let mut data = payload.clone();
    data.extend_from_slice(&sub(signature(b"FULL"), &[]));

    let extended = super::synthetic::xxxx(signature(b"DATA"), &big);
    data.extend_from_slice(&extended);

    let (plugin, info) = parse_record(data, 0);

    let subs = plugin.subrecords(&info).expect("subrecords");

    assert_eq!(subs.len(), 3);
    assert_eq!(subs[0].data(), b"Round\0");
    assert!(subs[1].data().is_empty());
    assert_eq!(subs[2].data(), big.as_slice());
}

#[test]
fn seeded_mutations_keep_plugin_indexing_bounded() {
    let compressed_payload = sub(signature(b"EDID"), b"Compressed\0");
    let compressed = record(
        signature(b"STAT"),
        flags(0x0004_0000),
        form(0x0100_0801),
        15,
        zlib_compress(&compressed_payload),
    );
    let plain = stat_record(0x0100_0800, sub(signature(b"FULL"), b"Mutate\0"));
    let grouped = group(0, 0, [plain, compressed].concat());
    let base = [hdr(0, 0, 1), grouped].concat();
    let mut state = 0x1234_5678u32;

    for _ in 0..256 {
        let mut bytes = base.clone();

        for _ in 0..3 {
            state = state.wrapping_mul(0x9e37_79b9).rotate_left(5) ^ 0x85eb_ca6b;

            let index = state as usize % bytes.len();

            state = state.wrapping_mul(0x9e37_79b9).rotate_left(5) ^ 0x85eb_ca6b;
            bytes[index] ^= (state >> 13) as u8;
        }

        if let Ok(plugin) = Plugin::builder().name("mutated.esp").bytes(bytes).build() {
            check_mutated_plugin(&plugin, base.len());
        }
    }
}

fn check_mutated_plugin(plugin: &Plugin, base_len: usize) {
    assert!(plugin.records().len() <= base_len / 24);
    assert!(plugin.groups().len() <= base_len / 24);

    for info in plugin.records() {
        if let Ok(data) = plugin.record_data(info) {
            assert!(data.len() <= MAX_DECOMPRESSED_SIZE);
        }

        let _ = plugin.subrecords(info);
    }
}
