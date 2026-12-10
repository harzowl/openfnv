//! Synthetic `LAND` fixtures built through the shared ESM builders.

use openfnv_formats::FormId;
use openfnv_formats::esm::{Plugin, RecordFlags};
use openfnv_formats::terrain::{Terrain, TerrainError};

use crate::support as builder;

/// The FormID every terrain fixture uses.
pub const FORM_ID: u32 = 0x0012_0000;

/// The `LTEX` FormID in fixture base layers.
pub const BASE_TEXTURE: u32 = 0x0000_0300;

/// The `LTEX` FormID in fixture alpha layers.
pub const ALPHA_TEXTURE: u32 = 0x0000_0400;

/// Builds a `LAND` record with a `DATA` flag word and the given subrecords.
pub fn land(data_flags: u32, subrecords: &[Vec<u8>]) -> Vec<u8> {
    builder::record(*b"LAND", 0, FORM_ID, &payload(data_flags, subrecords))
}

/// Builds a zlib-compressed `LAND` record.
pub fn compressed_land(data_flags: u32, subrecords: &[Vec<u8>]) -> Vec<u8> {
    let compressed = builder::compressed_data(&payload(data_flags, subrecords));

    builder::record(*b"LAND", RecordFlags::COMPRESSED, FORM_ID, &compressed)
}

/// Builds one `BTXT` subrecord for a quadrant.
pub fn base(quadrant: u8) -> Vec<u8> {
    builder::sub(*b"BTXT", &builder::layer(BASE_TEXTURE, quadrant, 0))
}

/// Builds an `ATXT` subrecord and its optional `VTXT` payload.
pub fn alpha(quadrant: u8, layer: i16, weights: &[(u16, f32)]) -> Vec<Vec<u8>> {
    let header = builder::sub(*b"ATXT", &builder::layer(ALPHA_TEXTURE, quadrant, layer));

    if weights.is_empty() {
        return vec![header];
    }

    let bytes: Vec<u8> = weights
        .iter()
        .flat_map(|(position, weight)| builder::weight(*position, *weight))
        .collect();

    vec![header, builder::sub(*b"VTXT", &bytes)]
}

/// Wraps one record in a minimal plugin.
pub fn plugin(record: &[u8]) -> Plugin {
    let bytes = builder::header(1.34, 0, &[], record);

    Plugin::open("Base.esm", bytes).expect("fixture plugin should parse")
}

/// Decodes the fixture's terrain through the plugin reader.
pub fn terrain(plugin: &Plugin) -> Terrain {
    Terrain::from_plugin(plugin, FormId::from_raw(FORM_ID))
        .expect("terrain should decode")
        .expect("LAND record should exist")
}

/// Decodes a fixture record and returns the error it raises.
pub fn error(record: &[u8]) -> TerrainError {
    match Terrain::from_plugin(&plugin(record), FormId::from_raw(FORM_ID)) {
        Err(error) => error,
        Ok(_) => panic!("expected terrain decoding to fail"),
    }
}

/// Builds the inner subrecord payload of a `LAND` record.
fn payload(data_flags: u32, subrecords: &[Vec<u8>]) -> Vec<u8> {
    let mut data = builder::sub(*b"DATA", &data_flags.to_le_bytes());

    for subrecord in subrecords {
        data.extend_from_slice(subrecord);
    }

    data
}
