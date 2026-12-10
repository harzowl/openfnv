//! Retail plugin structure checks. They run only when `OPENFNV_GAME_DATA_DIR`
//! is set.

use std::path::PathBuf;

use openfnv_formats::FormId;
use openfnv_formats::esm::{Plugin, Record};

/// `SCOLElectricityPylonWires2b` in the base master.
const PYLON_COLLECTION: u32 = 0x0016_3CF5;

#[test]
fn retail_static_collection_keeps_every_placement() {
    let Ok(root) = std::env::var("OPENFNV_GAME_DATA_DIR") else {
        return;
    };
    let path = PathBuf::from(root).join("FalloutNV.esm");
    let Ok(bytes) = std::fs::read(path) else {
        return;
    };
    let plugin = Plugin::open("FalloutNV.esm", bytes).expect("retail plugin parses");
    let record = plugin
        .record(FormId::from_raw(PYLON_COLLECTION))
        .expect("record lookup succeeds")
        .expect("collection exists");
    let Record::StaticCollection { static_collection } = record else {
        panic!("expected an SCOL record");
    };
    let counts: Vec<usize> = static_collection
        .parts
        .iter()
        .map(|part| part.placements.len())
        .collect();

    assert_eq!(counts, vec![2, 1, 2]);
}
