use openfnv_formats::FormId;
use openfnv_formats::esm::Signature;
use openfnv_formats::terrain::{GridPoint, SAMPLE_COUNT, Terrain, TerrainError, VHGT_LENGTH};

use crate::fixtures;
use crate::support as builder;

/// The `LAND` height flag.
const HEIGHTS: u32 = 0x0000_0001;

/// The `LAND` texture flag.
const TEXTURES: u32 = 0x0000_0004;

#[test]
fn decodes_a_compressed_record() {
    let heights = builder::sub(*b"VHGT", &builder::vhgt(1.0, &[0; SAMPLE_COUNT]));
    let record = fixtures::compressed_land(HEIGHTS, &[heights]);
    let terrain = fixtures::terrain(&fixtures::plugin(&record));

    assert_eq!(terrain.height_at(GridPoint::new(0, 0)), Some(8.0));
}

#[test]
fn rejects_a_bad_vhgt_size() {
    let heights = builder::sub(*b"VHGT", &builder::vhgt(0.0, &[0; SAMPLE_COUNT - 1]));
    let record = fixtures::land(HEIGHTS, &[heights]);

    match fixtures::error(&record) {
        TerrainError::BadSubrecordSize {
            signature,
            expected,
            actual,
        } => {
            assert_eq!(signature, Signature::VHGT);
            assert_eq!(expected, VHGT_LENGTH);
            assert_eq!(actual, VHGT_LENGTH - 1);
        }
        other => panic!("expected a bad VHGT size, got {other:?}"),
    }
}

#[test]
fn rejects_a_bad_vtxt_size() {
    let mut subrecords = fixtures::alpha(0, 0, &[]);
    subrecords.push(builder::sub(*b"VTXT", &[0u8; 7]));

    let record = fixtures::land(TEXTURES, &subrecords);

    assert!(matches!(
        fixtures::error(&record),
        TerrainError::BadVertexWeightSize { actual: 7, .. }
    ));
}

#[test]
fn returns_none_for_an_absent_record() {
    let plugin = fixtures::plugin(&[]);

    let terrain = Terrain::from_plugin(&plugin, FormId::from_raw(0x00FF_0000))
        .expect("absent records should not fail");

    assert!(terrain.is_none());
}

#[test]
fn rejects_a_record_that_is_not_land() {
    let stat = builder::record(*b"STAT", 0, fixtures::FORM_ID, &[]);
    let plugin = fixtures::plugin(&stat);

    assert!(matches!(
        Terrain::from_plugin(&plugin, FormId::from_raw(fixtures::FORM_ID)),
        Err(TerrainError::NotLandscape {
            signature: Signature::STAT,
            ..
        })
    ));
}

#[test]
fn missing_height_data_yields_no_vertices() {
    let record = fixtures::land(HEIGHTS, &[]);
    let terrain = fixtures::terrain(&fixtures::plugin(&record));

    assert!(terrain.heights.is_none());
    assert!(terrain.vertices().is_empty());
}
