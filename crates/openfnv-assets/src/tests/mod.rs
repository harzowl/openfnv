//! Asset source tests against a local install.

use crate::AssetSource;
use crate::source::addon_archive_paths;

fn data_dir() -> Option<std::path::PathBuf> {
    let directory = std::env::var_os("OPENFNV_GAME_DATA_DIR")?;

    Some(std::path::PathBuf::from(directory))
}

fn assert_retail_asset(source: &AssetSource, model_path: &str, texture_path: &str) {
    let model = source.read_model(model_path).expect("model");
    let texture = source.read_archive_path(texture_path).expect("texture");

    assert!(model.starts_with(b"Gamebryo File Format"));
    assert!(texture.starts_with(b"DDS "));
}

#[test]
fn opens_the_retail_archives_when_available() {
    let Some(directory) = data_dir() else {
        return;
    };
    let source = AssetSource::open(directory).expect("source");

    assert_retail_asset(
        &source,
        "architecture\\NCR\\SpinningWindmill.NIF",
        "textures\\architecture\\urban\\metalworkquad01.dds",
    );
}

#[test]
fn discovers_addon_main_archives_in_name_order() {
    let files = openfnv_test_support::write_files(&[
        openfnv_test_support::FileSpec::builder()
            .name("HonestHearts - Main.bsa")
            .bytes(b"")
            .build(),
        openfnv_test_support::FileSpec::builder()
            .name("Fallout - Meshes.bsa")
            .bytes(b"")
            .build(),
        openfnv_test_support::FileSpec::builder()
            .name("DeadMoney - Main.bsa")
            .bytes(b"")
            .build(),
        openfnv_test_support::FileSpec::builder()
            .name("Update.bsa")
            .bytes(b"")
            .build(),
    ]);
    let directory = files
        .paths
        .first()
        .and_then(|path| path.parent())
        .expect("temporary directory");
    let paths = addon_archive_paths(directory).expect("add-on archives");
    let names: Vec<_> = paths
        .iter()
        .filter_map(|path| path.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .collect();

    assert_eq!(names, ["DeadMoney - Main.bsa", "HonestHearts - Main.bsa"]);
}

#[test]
fn reads_addon_archives_when_available() {
    let Some(directory) = data_dir() else {
        return;
    };
    let source = AssetSource::open(directory).expect("source");

    assert_retail_asset(
        &source,
        "meshes\\nvdlc02\\sky\\nvdlc02rain.nif",
        "textures\\nvdlc02\\sky\\NVDLC02Rain.dds",
    );
}

#[test]
fn reads_dialogue_voice_assets_from_the_voice_archive_when_available() {
    let Some(directory) = data_dir() else {
        return;
    };
    let source = AssetSource::open(directory).expect("source");
    let voice = source
        .read_archive_path(
            r"sound\voice\falloutnv.esm\maleuniquedocmitchell\vcg01_vcg01docmitchelltopi_00105562_1.ogg",
        )
        .expect("voice asset");
    let lip = source
        .read_archive_path(
            r"sound\voice\falloutnv.esm\maleuniquedocmitchell\vcg01_vcg01docmitchelltopi_00105562_1.lip",
        )
        .expect("lip asset");

    assert!(voice.starts_with(b"OggS"));
    assert!(!lip.is_empty());
}

#[test]
fn reads_lod_settings_from_the_misc_archive_when_available() {
    let Some(directory) = data_dir() else {
        return;
    };
    let source = AssetSource::open(directory).expect("source");
    let settings = source
        .read_archive_path(r"LODSettings\WastelandNV.DLODSettings")
        .expect("lod settings");

    assert_eq!(settings.len(), 24);
    assert_eq!(&settings[0..4], &4u32.to_le_bytes());
}

#[test]
fn reports_a_missing_archive() {
    let error = match AssetSource::open("/nonexistent/openfnv-data") {
        Ok(_) => panic!("expected a missing archive"),
        Err(error) => error,
    };

    assert!(matches!(error, crate::AssetError::Archive { .. }));
}

#[test]
fn opens_addon_archives_in_plugin_load_order_when_available() {
    let Some(directory) = data_dir() else {
        return;
    };
    let source = AssetSource::builder()
        .data_dir(&directory)
        .plugins(["FalloutNV.esm", "HonestHearts.esm", "DeadMoney.esm"])
        .build()
        .expect("source");

    assert_retail_asset(
        &source,
        r"meshes\nvdlc02\sky\nvdlc02rain.nif",
        r"textures\nvdlc02\sky\NVDLC02Rain.dds",
    );
}
