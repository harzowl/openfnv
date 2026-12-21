//! Settings schema tests.

use repo_tools::config::clap::ColorChoice;

use super::*;

mod accessors;

fn settings_field(section_key: &str, field_key: &str) -> &'static repo_tools::config::FieldMeta {
    let section = Settings::SECTIONS
        .iter()
        .find(|section| section.key == section_key)
        .expect("settings section");

    section
        .fields
        .iter()
        .find(|field| field.binding.key == field_key)
        .expect("settings field")
}

#[test]
fn composed_sections_load_flat_toml_keys() {
    let path = std::env::temp_dir().join(format!(
        "openfnv-composed-sections-{}.toml",
        std::process::id()
    ));
    let text = r#"
[paths]
game_data_dir = "openfnv-game-data"

[graphics]
antialiasing = "msaa4"
bloom = true
auto_exposure = false
grids_to_load = 7
precipitation = false

[lod]
split_distance_multiplier = 2.0
object_fade_multiplier = 9.0
block_load_distance = 9000.0
"#;
    std::fs::write(&path, text).expect("write config");

    let path_text = path.to_str().expect("utf-8 path").to_string();
    let settings = Settings::try_load_from([
        "openfnv",
        "--config",
        path_text.as_str(),
        "--data-dir",
        "openfnv-data",
    ])
    .expect("load composed sections");

    let _ = std::fs::remove_file(path);

    assert_eq!(settings.graphics.antialiasing, Antialiasing::MsaaFour);
    assert!(settings.graphics.effects.bloom);
    assert!(!settings.graphics.effects.auto_exposure);
    assert_eq!(settings.graphics.effects.grids_to_load, 7);
    assert!(!settings.graphics.effects.precipitation);
    assert!((settings.lod.terrain.split_distance_multiplier - 2.0).abs() < f32::EPSILON);
    assert!((settings.lod.fades.object_fade_multiplier - 9.0).abs() < f32::EPSILON);
    assert!((settings.lod.distances.block_load_distance - 9000.0).abs() < f32::EPSILON);
}

#[test]
fn help_snapshot_is_plain_and_stable() {
    let help = Settings::command()
        .color(ColorChoice::Never)
        .render_long_help()
        .to_string();

    assert_eq!(help, include_str!("../../tests/help.snapshot"));
}

#[derive(Debug, SettingsSchema)]
#[config(prefix = "OPENFNV", file = "override-test.toml", title = "Override")]
struct OverrideSettings {
    /// Graphics section linked to the Graphics page.
    #[config(section, in_ui = "Graphics", ui = "toggle")]
    graphics: OverrideGraphics,

    /// Display section linked to the Display page.
    #[config(section, in_ui = "Display")]
    display: OverrideDisplay,
}

#[derive(Debug, SettingsSchema)]
struct OverrideGraphics {
    /// Inherits the section page and widget.
    #[config(default = true)]
    inherited: bool,

    /// Hidden from the in-game page.
    #[config(default = true, in_ui = false)]
    hidden: bool,

    /// Moved to the Display in-game page.
    #[config(default = true, in_ui = "Display")]
    moved: bool,

    /// Overrides the section widget with a slider.
    #[config(default = 0.5, ui = "slider", min = 0.0, max = 1.0, step = 0.1)]
    brightness: f32,
}

#[derive(Debug, SettingsSchema)]
struct OverrideDisplay {
    /// Display section field inheriting its page.
    #[config(default = true)]
    vsync: bool,
}

fn override_graphics_field(key: &str) -> &'static repo_tools::config::FieldMeta {
    OverrideSettings::SECTIONS
        .iter()
        .find(|section| section.key == "graphics")
        .expect("graphics section")
        .fields
        .iter()
        .find(|field| field.binding.key == key)
        .expect("field")
}

#[test]
fn ui_overrides_and_slider_metadata_are_preserved() {
    let values = OverrideSettings {
        graphics: OverrideGraphics {
            inherited: true,
            hidden: true,
            moved: true,
            brightness: 0.5,
        },
        display: OverrideDisplay { vsync: true },
    };
    assert!(values.graphics.inherited && values.graphics.hidden);
    assert!(values.graphics.moved && values.display.vsync);
    assert!((values.graphics.brightness - 0.5).abs() < f32::EPSILON);

    let graphics = OverrideSettings::SECTIONS
        .iter()
        .find(|section| section.key == "graphics")
        .expect("graphics section");
    assert_eq!(graphics.in_ui, Some("Graphics"));
    assert_eq!(graphics.ui, Some(repo_tools::config::UiControl::Toggle));
}

#[test]
fn field_overrides_hide_move_and_slider_ranges_are_preserved() {
    let inherited = override_graphics_field("inherited");
    assert!(inherited.in_app.placement.is_none());
    assert!(inherited.in_app.control.is_none());
    assert_eq!(
        override_graphics_field("hidden").in_app.placement,
        Some(repo_tools::config::UiOverride::Hide)
    );
    assert_eq!(
        override_graphics_field("moved").in_app.placement,
        Some(repo_tools::config::UiOverride::Page { page: "Display" })
    );

    let brightness = override_graphics_field("brightness");
    assert_eq!(
        brightness.in_app.control,
        Some(repo_tools::config::UiControl::Slider)
    );
    assert_eq!(
        brightness.in_app.range,
        Some(repo_tools::config::UiRange {
            min: 0.0,
            max: 1.0,
            step: 0.1
        })
    );
}

#[test]
fn cli_typo_suggests_the_dedicated_option() {
    let error = Settings::command()
        .try_get_matches_from(["openfnv", "--gam-data-dir", "/x"])
        .expect_err("unknown option");

    assert!(error.to_string().contains("--game-data-dir"), "{error}");
}

#[test]
fn generated_reference_uses_sections_not_tables() {
    let markdown = Settings::markdown();

    assert!(markdown.contains("### `--game-data-dir <GAME_DATA_DIR>`"));
    assert!(markdown.contains("- TOML: `paths.game_data_dir`"));
    assert!(markdown.contains("- TOML: `graphics.antialiasing`"));
    assert!(markdown.contains("`msaa8`"));
    assert!(markdown.contains("Possible values:"));
    assert!(!markdown.contains('|'), "{markdown}");
}

#[test]
fn graphics_links_to_the_in_game_page() {
    let graphics = Settings::SECTIONS
        .iter()
        .find(|section| section.key == "graphics")
        .expect("graphics section");
    assert_eq!(graphics.in_ui, Some("Graphics"));
    assert!(graphics.fields.iter().any(|field| {
        field.binding.key == "antialiasing"
            && field.in_app.control == Some(repo_tools::config::UiControl::Options)
    }));
    assert!(graphics.fields.iter().any(|field| {
        field.binding.key == "bloom"
            && field.in_app.control == Some(repo_tools::config::UiControl::Toggle)
            && field.behavior.conflicts == ["auto_exposure"]
    }));
    assert!(graphics.fields.iter().any(|field| {
        field.binding.key == "auto_exposure"
            && field.in_app.control == Some(repo_tools::config::UiControl::Toggle)
            && field.behavior.conflicts == ["bloom"]
    }));
    assert!(
        Settings::SECTIONS
            .iter()
            .find(|section| section.key == "paths")
            .is_some_and(|section| section.in_ui.is_none())
    );

    let debug = Settings::SECTIONS
        .iter()
        .find(|section| section.key == "debug")
        .expect("debug section");
    assert!(debug.fields.iter().any(|field| {
        field.binding.key == "game_hour"
            && field.in_app.format == Some(repo_tools::config::UiFormat::Clock)
    }));
    assert!(debug.in_ui.is_none());

    let display = Settings::SECTIONS
        .iter()
        .find(|section| section.key == "display")
        .expect("display section");
    assert_eq!(display.in_ui, Some("Display"));
    assert!(display.fields.iter().any(|field| {
        field.binding.key == "vsync"
            && field.in_app.control == Some(repo_tools::config::UiControl::Toggle)
    }));
}

#[test]
fn grids_to_load_normalizes_like_the_original_window_rule() {
    let mut graphics = Graphics::default();

    assert_eq!(graphics.effects.grids_to_load, 5);
    assert_eq!(graphics.cell_radius(), 2);

    for (grids, radius) in [(1, 2), (4, 2), (5, 2), (6, 3), (7, 3), (8, 4)] {
        graphics.effects.grids_to_load = grids;
        assert_eq!(graphics.cell_radius(), radius, "grids={grids}");
    }
}

#[test]
fn grids_to_load_is_config_only_and_records_the_original_key() {
    let field = settings_field("graphics", "grids_to_load");

    assert!(field.behavior.config);
    assert_eq!(field.documentation.default, Some("5"));
    assert_eq!(field.binding.legacy_field, Some("uGridsToLoad"));
    assert_eq!(
        field.in_app.placement,
        Some(repo_tools::config::UiOverride::Hide)
    );
    assert_eq!(field.binding.long, None);
    assert_eq!(field.binding.env, None);
}

#[test]
fn precipitation_defaults_on_and_records_the_original_key() {
    let mut settings = Settings::default();
    let field = settings_field("graphics", "precipitation");

    assert!(settings.graphics.effects.precipitation);
    assert!(field.behavior.config);
    assert_eq!(field.documentation.default, Some("true"));
    assert_eq!(field.binding.legacy_field, Some("bPrecipitation"));
    assert_eq!(
        field.in_app.control,
        Some(repo_tools::config::UiControl::Toggle)
    );
    assert_eq!(field.in_app.placement, None);
    assert_eq!(
        settings.in_ui_value("graphics", "precipitation"),
        Some(UiValue::Bool { value: true })
    );
    assert!(settings.set_in_ui_value("graphics", "precipitation", UiValue::Bool { value: false }));
    assert!(!settings.graphics.effects.precipitation);
}

#[test]
fn antialiasing_names_and_samples_match_the_retail_choices() {
    assert_eq!(Antialiasing::default(), Antialiasing::Off);
    assert_eq!(Antialiasing::Off.samples(), 0);
    assert_eq!(Antialiasing::MsaaTwo.samples(), 2);
    assert_eq!(Antialiasing::MsaaFour.samples(), 4);
    assert_eq!(Antialiasing::MsaaEight.samples(), 8);
    assert_eq!(Antialiasing::Off.to_string(), "off");
    assert_eq!(Antialiasing::MsaaEight.to_string(), "msaa8");
    assert_eq!("msaa2".parse::<Antialiasing>(), Ok(Antialiasing::MsaaTwo));
    assert!("msaa3".parse::<Antialiasing>().is_err());
}

#[test]
fn defaults_and_display_accessors_come_from_the_schema() {
    let mut settings = Settings::default();
    assert!(settings.display.vsync);
    assert_eq!(settings.graphics.antialiasing, Antialiasing::Off);
    assert!(!settings.graphics.effects.bloom);
    assert!(settings.graphics.effects.auto_exposure);
    assert!((settings.debug.move_speed - 308.0).abs() < f32::EPSILON);
    assert!((settings.debug.game_hour - 10.0).abs() < f32::EPSILON);
    assert!(!settings.debug.flying);

    assert_eq!(
        settings.in_ui_value("display", "vsync"),
        Some(UiValue::Bool { value: true })
    );
    assert!(settings.set_in_ui_value("display", "vsync", UiValue::Bool { value: false }));
    assert!(!settings.display.vsync);
}

#[test]
fn graphics_accessors_update_antialiasing() {
    let mut settings = Settings::default();

    assert_eq!(
        settings.in_ui_value("graphics", "antialiasing"),
        Some(UiValue::Text {
            value: "off".to_string()
        })
    );
    assert!(settings.set_in_ui_value(
        "graphics",
        "antialiasing",
        UiValue::Text {
            value: "msaa8".to_string()
        }
    ));
    assert_eq!(settings.graphics.antialiasing, Antialiasing::MsaaEight);
    assert!(!settings.set_in_ui_value(
        "graphics",
        "antialiasing",
        UiValue::Text {
            value: "bogus".to_string()
        }
    ));
    assert_eq!(settings.graphics.antialiasing, Antialiasing::MsaaEight);
}

#[test]
fn graphics_accessors_update_effects() {
    let mut settings = Settings::default();

    assert!(settings.set_in_ui_value("graphics", "bloom", UiValue::Bool { value: true }));
    assert!(settings.graphics.effects.bloom);
    assert!(!settings.graphics.effects.auto_exposure);
    assert!(settings.set_in_ui_value("graphics", "auto_exposure", UiValue::Bool { value: true }));
    assert!(settings.graphics.effects.auto_exposure);
    assert!(!settings.graphics.effects.bloom);
    assert!(settings.set_in_ui_value("graphics", "auto_exposure", UiValue::Bool { value: false }));
    assert!(!settings.graphics.effects.auto_exposure);
}
