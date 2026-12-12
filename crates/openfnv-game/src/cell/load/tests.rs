//! Retail-data helpers for the loader tests.

use openfnv_formats::esm::{LoadOrder, Plugin};

/// Opens the retail base master when the data directory is configured.
pub(crate) fn retail_order() -> Option<LoadOrder> {
    let directory = std::env::var("OPENFNV_GAME_DATA_DIR").ok()?;
    let bytes = std::fs::read(std::path::PathBuf::from(directory).join("FalloutNV.esm")).ok()?;
    let plugin = Plugin::open("FalloutNV.esm", bytes).ok()?;

    LoadOrder::new(vec![plugin]).ok()
}
