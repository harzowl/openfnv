//! Synthetic ESM byte builders.
//!
//! Each test binary compiles this module separately and uses only part of it,
//! so unused helpers are expected in any one target.

#![allow(dead_code)]

use std::io::Read;

use flate2::Compression;
use flate2::read::ZlibEncoder;
use openfnv_formats::FormId;
use openfnv_formats::esm::{Plugin, Record};

/// The `TES4` header record length.
const HEADER_LENGTH: usize = 24;

/// The subrecord header length.
const SUBRECORD_LENGTH: usize = 6;

/// The group header length.
const GROUP_LENGTH: usize = 24;

/// Encodes a four-byte signature as a group label.
pub fn label(signature: [u8; 4]) -> u32 {
    u32::from_le_bytes(signature)
}

/// Packs an exterior cell grid label. The bytes are Y then X.
pub fn grid_label(x: i8, y: i8) -> u32 {
    u32::from_le_bytes([y as u8, x as u8, 0, 0])
}

/// Builds one subrecord.
pub fn sub(signature: [u8; 4], data: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(SUBRECORD_LENGTH + data.len());
    bytes.extend_from_slice(&signature);
    bytes.extend_from_slice(&(data.len() as u16).to_le_bytes());
    bytes.extend_from_slice(data);
    bytes
}

/// Builds an `XXXX`-prefixed subrecord with a 32-bit size.
pub fn extended_sub(signature: [u8; 4], data: &[u8]) -> Vec<u8> {
    let mut bytes = sub(*b"XXXX", &(data.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&signature);
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.extend_from_slice(data);
    bytes
}

/// Packs floats as little-endian bytes.
pub fn floats(values: &[f32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

/// Builds one record.
pub fn record(signature: [u8; 4], flags: u32, form_id: u32, data: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(HEADER_LENGTH + data.len());
    bytes.extend_from_slice(&signature);
    bytes.extend_from_slice(&(data.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&flags.to_le_bytes());
    bytes.extend_from_slice(&form_id.to_le_bytes());
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes.extend_from_slice(&15u16.to_le_bytes());
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.extend_from_slice(data);
    bytes
}

/// Builds one group whose size includes its header.
pub fn group(kind: i32, label: u32, children: &[u8]) -> Vec<u8> {
    let size = GROUP_LENGTH + children.len();
    let mut bytes = Vec::with_capacity(size);
    bytes.extend_from_slice(b"GRUP");
    bytes.extend_from_slice(&(size as u32).to_le_bytes());
    bytes.extend_from_slice(&label.to_le_bytes());
    bytes.extend_from_slice(&kind.to_le_bytes());
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes.extend_from_slice(children);
    bytes
}

/// Builds the `HEDR` payload.
pub fn hedr(version: f32, record_count: u32, next_object_id: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity(12);
    data.extend_from_slice(&version.to_le_bytes());
    data.extend_from_slice(&record_count.to_le_bytes());
    data.extend_from_slice(&next_object_id.to_le_bytes());
    data
}

/// Builds a plugin header record plus arbitrary children.
pub fn header(version: f32, flags: u32, masters: &[&str], children: &[u8]) -> Vec<u8> {
    let mut data = sub(*b"HEDR", &hedr(version, 0, 0));

    for master in masters {
        let mut name = master.as_bytes().to_vec();
        name.push(0);
        data.extend_from_slice(&sub(*b"MAST", &name));
    }

    let mut bytes = record(*b"TES4", flags, 0, &data);
    bytes.extend_from_slice(children);
    bytes
}

/// Builds a zlib-compressed record payload, including its size prefix.
pub fn compressed_data(data: &[u8]) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(data, Compression::default());
    let mut compressed = Vec::new();
    encoder
        .read_to_end(&mut compressed)
        .expect("compressing a fixture should succeed");

    let mut bytes = Vec::new();
    bytes.extend_from_slice(&(data.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&compressed);
    bytes
}

/// Builds a `VHGT` payload from a base and signed deltas.
pub fn vhgt(base: f32, deltas: &[i8]) -> Vec<u8> {
    let mut bytes = base.to_le_bytes().to_vec();
    bytes.extend(deltas.iter().map(|delta| *delta as u8));
    bytes.extend_from_slice(VHGT_PADDING);

    bytes
}

/// Packs signed bytes, such as the triples in `VNML`.
pub fn signed_bytes(values: &[i8]) -> Vec<u8> {
    values.iter().map(|value| *value as u8).collect()
}

/// Builds one eight-byte `BTXT` or `ATXT` header.
pub fn layer(texture: u32, quadrant: u8, layer: i16) -> Vec<u8> {
    let mut bytes = texture.to_le_bytes().to_vec();
    bytes.push(quadrant);
    bytes.push(0);
    bytes.extend_from_slice(&layer.to_le_bytes());

    bytes
}

/// Builds one eight-byte `VTXT` entry.
pub fn weight(position: u16, weight: f32) -> Vec<u8> {
    let mut bytes = position.to_le_bytes().to_vec();
    bytes.extend_from_slice(WEIGHT_RESERVED);
    bytes.extend_from_slice(&weight.to_le_bytes());

    bytes
}

/// The three unused trailing bytes of a `VHGT` payload.
const VHGT_PADDING: &[u8] = &[0, 0, 0];

/// The two unused bytes after the position in a `VTXT` entry.
const WEIGHT_RESERVED: &[u8] = &[0, 0];

/// Opens a synthetic plugin with the given top-level records.
pub fn plugin_with(records: &[u8]) -> Plugin {
    let bytes = header(1.34, 0, &[], records);

    Plugin::open("Base.esm", bytes).expect("synthetic plugin should parse")
}

/// Looks up a record and unwraps it.
pub fn lookup(plugin: &Plugin, form_id: u32) -> Record {
    plugin
        .record(FormId::from_raw(form_id))
        .expect("record should parse")
        .expect("record should exist")
}
