//! Mutually exclusive setting tests.

use openfnv_config::OpenFnvConfig;

#[derive(Debug, OpenFnvConfig)]
#[config(prefix = "OPENFNV", file = "conflict-test.toml", title = "Conflict")]
struct Settings {
    /// Graphics mode options.
    #[config(section)]
    graphics: Graphics,
}

#[derive(Debug, OpenFnvConfig)]
struct Graphics {
    /// Whether HDR mode runs.
    #[config(default = true)]
    hdr: bool,

    /// Whether standalone bloom runs.
    #[config(default = false, conflict = ["hdr"])]
    bloom: bool,
}

fn load(values: &[&str]) -> Result<Settings, openfnv_config::ConfigError> {
    Settings::try_load_from(values.iter().map(std::ffi::OsString::from))
}

#[test]
fn conflict_metadata_and_reference_are_symmetric() {
    let graphics = Settings::SECTIONS
        .iter()
        .find(|section| section.key == "graphics")
        .expect("graphics section");
    let field = |key: &str| {
        graphics
            .fields
            .iter()
            .find(|field| field.key == key)
            .expect("field")
    };

    assert_eq!(field("hdr").conflicts, ["bloom"]);
    assert_eq!(field("bloom").conflicts, ["hdr"]);
    assert!(Settings::markdown().contains("- Conflicts: `hdr`"));
}

#[test]
fn both_enabled_settings_are_rejected() {
    let error = load(&["openfnv", "--set", "graphics.bloom=true"]).expect_err("conflict");

    assert!(error.to_string().contains("graphics.hdr"), "{error}");
    assert!(error.to_string().contains("graphics.bloom"), "{error}");

    let settings = load(&[
        "openfnv",
        "--set",
        "graphics.hdr=false",
        "--set",
        "graphics.bloom=true",
    ])
    .expect("one mode");

    assert!(!settings.graphics.hdr);
    assert!(settings.graphics.bloom);
}

#[test]
fn enabling_one_toggle_disables_the_other() {
    let mut settings = Settings::default();

    assert!(settings.graphics.hdr);
    assert!(!settings.graphics.bloom);
    assert!(settings.set_in_game_value(
        "graphics",
        "bloom",
        openfnv_config::InGameValue::Bool { value: true }
    ));
    assert!(settings.graphics.bloom);
    assert!(!settings.graphics.hdr);
    assert!(settings.set_in_game_value(
        "graphics",
        "hdr",
        openfnv_config::InGameValue::Bool { value: true }
    ));
    assert!(settings.graphics.hdr);
    assert!(!settings.graphics.bloom);
}
