//! Integration test against a locally owned retail archive.

use std::path::PathBuf;

use openfnv_formats_bsa::Archive;

#[test]
fn reads_a_real_archive_when_the_game_data_is_available() {
    let Some(data_dir) = std::env::var_os("OPENFNV_GAME_DATA_DIR") else {
        return;
    };
    let path = PathBuf::from(data_dir).join("Fallout - Misc.bsa");

    if !path.is_file() {
        return;
    }

    let archive = Archive::open(&path).expect("open the retail archive");
    let files = archive.list_all();

    assert!(!files.is_empty());

    let Some(first) = files.first() else {
        return;
    };

    archive.read(first).expect("read one real file");
}
