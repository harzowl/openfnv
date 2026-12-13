//! Asset source tests against a local install.

use crate::AssetSource;

fn data_dir() -> Option<std::path::PathBuf> {
    let directory = std::env::var_os("OPENFNV_GAME_DATA_DIR")?;

    Some(std::path::PathBuf::from(directory))
}

#[test]
fn opens_the_retail_archives_when_available() {
    let Some(directory) = data_dir() else {
        return;
    };
    let source = AssetSource::open(directory).expect("source");
    let model = source
        .read_model("architecture\\NCR\\SpinningWindmill.NIF")
        .expect("model");
    let texture = source
        .read_archive_path("textures\\architecture\\urban\\metalworkquad01.dds")
        .expect("texture");

    assert!(model.starts_with(b"Gamebryo File Format"));
    assert!(texture.starts_with(b"DDS "));
}

#[test]
fn reports_a_missing_archive() {
    let error = match AssetSource::open("/nonexistent/openfnv-data") {
        Ok(_) => panic!("expected a missing archive"),
        Err(error) => error,
    };

    assert!(matches!(error, crate::AssetError::Archive { .. }));
}
