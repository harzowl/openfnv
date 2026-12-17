//! Settings schema tests.

use openfnv_config::clap::ColorChoice;

use super::*;

fn settings_field(section_key: &str, field_key: &str) -> &'static openfnv_config::FieldMeta {
    let section = Settings::SECTIONS
        .iter()
        .find(|section| section.key == section_key)
        .expect("settings section");

    section
        .fields
        .iter()
        .find(|field| field.key == field_key)
        .expect("settings field")
}

#[test]
fn help_snapshot_is_plain_and_stable() {
    let help = Settings::command()
        .color(ColorChoice::Never)
        .render_long_help()
        .to_string();

    assert_eq!(help, include_str!("../../tests/help.snapshot"));
}

#[derive(Debug, OpenFnvConfig)]
#[config(prefix = "OPENFNV", file = "override-test.toml", title = "Override")]
struct OverrideSettings {
    /// Graphics section linked to the Graphics page.
    #[config(section, in_game = "Graphics", ui = "toggle")]
    graphics: OverrideGraphics,

    /// Display section linked to the Display page.
    #[config(section, in_game = "Display")]
    display: OverrideDisplay,
}

#[derive(Debug, OpenFnvConfig)]
struct OverrideGraphics {
    /// Inherits the section page and widget.
    #[config(default = true)]
    inherited: bool,

    /// Hidden from the in-game page.
    #[config(default = true, in_game = false)]
    hidden: bool,

    /// Moved to the Display in-game page.
    #[config(default = true, in_game = "Display")]
    moved: bool,

    /// Overrides the section widget with a slider.
    #[config(default = 0.5, ui = "slider", min = 0.0, max = 1.0, step = 0.1)]
    brightness: f32,
}

#[derive(Debug, OpenFnvConfig)]
struct OverrideDisplay {
    /// Display section field inheriting its page.
    #[config(default = true)]
    vsync: bool,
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
    assert_eq!(graphics.in_game, Some("Graphics"));
    assert_eq!(graphics.ui, Some(openfnv_config::UiControl::Toggle));

    let field = |key: &str| {
        graphics
            .fields
            .iter()
            .find(|field| field.key == key)
            .expect("field")
    };
    assert!(field("inherited").in_game.is_none());
    assert!(field("inherited").ui.is_none());
    assert_eq!(
        field("hidden").in_game,
        Some(openfnv_config::InGameOverride::Hide)
    );
    assert_eq!(
        field("moved").in_game,
        Some(openfnv_config::InGameOverride::Page { page: "Display" })
    );
    assert_eq!(
        field("brightness").ui,
        Some(openfnv_config::UiControl::Slider)
    );
    assert_eq!(
        field("brightness").range,
        Some(openfnv_config::UiRange {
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
    assert_eq!(graphics.in_game, Some("Graphics"));
    assert!(graphics.fields.iter().any(|field| {
        field.key == "antialiasing" && field.ui == Some(openfnv_config::UiControl::Options)
    }));
    assert!(graphics.fields.iter().any(|field| {
        field.key == "bloom"
            && field.ui == Some(openfnv_config::UiControl::Toggle)
            && field.conflicts == ["auto_exposure"]
    }));
    assert!(graphics.fields.iter().any(|field| {
        field.key == "auto_exposure"
            && field.ui == Some(openfnv_config::UiControl::Toggle)
            && field.conflicts == ["bloom"]
    }));
    assert!(
        Settings::SECTIONS
            .iter()
            .find(|section| section.key == "paths")
            .is_some_and(|section| section.in_game.is_none())
    );

    let debug = Settings::SECTIONS
        .iter()
        .find(|section| section.key == "debug")
        .expect("debug section");
    assert!(debug.fields.iter().any(|field| {
        field.key == "game_hour" && field.format == Some(openfnv_config::UiFormat::Clock)
    }));
    assert!(debug.in_game.is_none());

    let display = Settings::SECTIONS
        .iter()
        .find(|section| section.key == "display")
        .expect("display section");
    assert_eq!(display.in_game, Some("Display"));
    assert!(display.fields.iter().any(|field| {
        field.key == "vsync" && field.ui == Some(openfnv_config::UiControl::Toggle)
    }));
}

#[test]
fn grids_to_load_normalizes_like_the_original_window_rule() {
    let mut graphics = Graphics::default();

    assert_eq!(graphics.grids_to_load, 5);
    assert_eq!(graphics.cell_radius(), 2);

    for (grids, radius) in [(1, 2), (4, 2), (5, 2), (6, 3), (7, 3), (8, 4)] {
        graphics.grids_to_load = grids;
        assert_eq!(graphics.cell_radius(), radius, "grids={grids}");
    }
}

#[test]
fn grids_to_load_is_config_only_and_records_the_original_key() {
    let field = settings_field("graphics", "grids_to_load");

    assert!(field.config);
    assert_eq!(field.default, Some("5"));
    assert_eq!(field.ini_field, Some("uGridsToLoad"));
    assert_eq!(field.in_game, Some(openfnv_config::InGameOverride::Hide));
    assert_eq!(field.long, None);
    assert_eq!(field.env, None);
}

#[test]
fn precipitation_defaults_on_and_records_the_original_key() {
    let mut settings = Settings::default();
    let field = settings_field("graphics", "precipitation");

    assert!(settings.graphics.precipitation);
    assert!(field.config);
    assert_eq!(field.default, Some("true"));
    assert_eq!(field.ini_field, Some("bPrecipitation"));
    assert_eq!(field.ui, Some(openfnv_config::UiControl::Toggle));
    assert_eq!(field.in_game, None);
    assert_eq!(
        settings.in_game_value("graphics", "precipitation"),
        Some(InGameValue::Bool { value: true })
    );
    assert!(settings.set_in_game_value(
        "graphics",
        "precipitation",
        InGameValue::Bool { value: false }
    ));
    assert!(!settings.graphics.precipitation);
}

#[test]
fn antialiasing_names_and_samples_match_the_retail_choices() {
    assert_eq!(Antialiasing::default(), Antialiasing::Off);
    assert_eq!(Antialiasing::Off.samples(), 0);
    assert_eq!(Antialiasing::Msaa2.samples(), 2);
    assert_eq!(Antialiasing::Msaa4.samples(), 4);
    assert_eq!(Antialiasing::Msaa8.samples(), 8);
    assert_eq!(Antialiasing::Off.to_string(), "off");
    assert_eq!(Antialiasing::Msaa8.to_string(), "msaa8");
    assert_eq!("msaa2".parse::<Antialiasing>(), Ok(Antialiasing::Msaa2));
    assert!("msaa3".parse::<Antialiasing>().is_err());
}

#[test]
fn defaults_and_in_game_accessors_come_from_the_schema() {
    let mut settings = Settings::default();
    assert!(settings.display.vsync);
    assert_eq!(settings.graphics.antialiasing, Antialiasing::Off);
    assert!(!settings.graphics.bloom);
    assert!(settings.graphics.auto_exposure);
    assert!((settings.debug.move_speed - 308.0).abs() < f32::EPSILON);
    assert!((settings.debug.game_hour - 10.0).abs() < f32::EPSILON);
    assert!(!settings.debug.flying);

    assert_eq!(
        settings.in_game_value("display", "vsync"),
        Some(InGameValue::Bool { value: true })
    );
    assert!(settings.set_in_game_value("display", "vsync", InGameValue::Bool { value: false }));
    assert!(!settings.display.vsync);

    assert_eq!(
        settings.in_game_value("graphics", "antialiasing"),
        Some(InGameValue::Text {
            value: "off".to_string()
        })
    );
    assert!(settings.set_in_game_value(
        "graphics",
        "antialiasing",
        InGameValue::Text {
            value: "msaa8".to_string()
        }
    ));
    assert_eq!(settings.graphics.antialiasing, Antialiasing::Msaa8);
    assert!(!settings.set_in_game_value(
        "graphics",
        "antialiasing",
        InGameValue::Text {
            value: "bogus".to_string()
        }
    ));
    assert_eq!(settings.graphics.antialiasing, Antialiasing::Msaa8);
    assert!(settings.set_in_game_value("graphics", "bloom", InGameValue::Bool { value: true }));
    assert!(settings.graphics.bloom);
    assert!(!settings.graphics.auto_exposure);
    assert!(settings.set_in_game_value(
        "graphics",
        "auto_exposure",
        InGameValue::Bool { value: true }
    ));
    assert!(settings.graphics.auto_exposure);
    assert!(!settings.graphics.bloom);
    assert!(settings.set_in_game_value(
        "graphics",
        "auto_exposure",
        InGameValue::Bool { value: false }
    ));
    assert!(!settings.graphics.auto_exposure);
}

#[test]
fn debug_hdr_overrides_start_off_with_schema_sliders() {
    let settings = Settings::default();
    assert!(!settings.debug.hdr_override);
    assert!((settings.debug.hdr_target_luminance - 1.2).abs() < f32::EPSILON);
    assert!((settings.debug.hdr_upper_luminance_clamp - 1.0).abs() < f32::EPSILON);
    assert!((settings.debug.hdr_eye_adapt_speed - 0.9).abs() < f32::EPSILON);
    assert!((settings.debug.hdr_bright_clamp - 0.6).abs() < f32::EPSILON);
    assert!((settings.debug.hdr_bright_scale - 2.0).abs() < f32::EPSILON);
    assert!((settings.debug.hdr_blur_radius - 7.0).abs() < f32::EPSILON);
    assert!((settings.debug.hdr_min_exposure - 0.5).abs() < f32::EPSILON);
    assert!((settings.debug.hdr_max_exposure - 2.0).abs() < f32::EPSILON);

    let toggle = settings_field("debug", "hdr_override");
    assert_eq!(toggle.ui, Some(openfnv_config::UiControl::Toggle));

    let slider = settings_field("debug", "hdr_target_luminance");
    assert_eq!(slider.ui, Some(openfnv_config::UiControl::Slider));
    assert_eq!(
        slider.range,
        Some(openfnv_config::UiRange {
            min: 0.1,
            max: 4.0,
            step: 0.05,
        })
    );
}

#[test]
fn linked_in_game_settings_reset_and_enable_rules() {
    let mut settings = Settings::default();
    let enable = InGameValue::Bool { value: true };
    assert!(settings.set_in_game_value("graphics", "bloom", enable));
    assert!(settings.graphics.bloom);
    assert!(!settings.graphics.auto_exposure);
    assert!(settings.reset_in_game_value("graphics", "bloom"));
    assert!(!settings.graphics.bloom);

    assert!(settings.set_in_game_value(
        "graphics",
        "antialiasing",
        InGameValue::Text {
            value: "msaa2".to_string()
        }
    ));
    assert_eq!(settings.graphics.antialiasing, Antialiasing::Msaa2);
    assert!(settings.reset_in_game_value("graphics", "antialiasing"));
    assert_eq!(settings.graphics.antialiasing, Antialiasing::Off);
}

#[test]
fn enum_metadata_carries_the_ui_label() {
    let field = settings_field("graphics", "antialiasing");
    let labels = field
        .values
        .iter()
        .map(openfnv_config::ValueMeta::display_label)
        .collect::<Vec<_>>();
    assert_eq!(labels, ["Off", "2x", "4x", "8x"]);
}

#[test]
fn target_filters_separate_cpu_gpu_and_frame() {
    assert!(TraceTargets::Cpu.records_span("openfnv_host"));
    assert!(!TraceTargets::Cpu.records_span("openfnv_render"));
    assert!(TraceTargets::Gpu.records_span("openfnv_render"));
    assert!(!TraceTargets::Gpu.records_span("openfnv_host"));
    assert!(!TraceTargets::Frame.records_span("openfnv_host"));
    assert!(TraceTargets::Frame.records_frame());
    assert!(!TraceTargets::Off.records_frame());
}

#[test]
fn quest_script_delay_is_config_only_and_records_the_original_key() {
    let settings = Settings::default();
    let field = settings_field("gameplay", "quest_script_delay");

    assert!((settings.gameplay.quest_script_delay - 5.0).abs() < f32::EPSILON);
    assert!(field.config);
    assert_eq!(field.default, Some("5"));
    assert_eq!(field.ini_field, Some("fQuestScriptDelayTime"));
    assert_eq!(field.long, None);
    assert_eq!(field.env, None);
}
