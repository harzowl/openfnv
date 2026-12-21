use super::*;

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
    assert_eq!(
        toggle.in_app.control,
        Some(repo_tools::config::UiControl::Toggle)
    );

    let slider = settings_field("debug", "hdr_target_luminance");
    assert_eq!(
        slider.in_app.control,
        Some(repo_tools::config::UiControl::Slider)
    );
    assert_eq!(
        slider.in_app.range,
        Some(repo_tools::config::UiRange {
            min: 0.1,
            max: 4.0,
            step: 0.05,
        })
    );
}

#[test]
fn linked_in_game_settings_reset_and_enable_rules() {
    let mut settings = Settings::default();
    let enable = UiValue::Bool { value: true };
    assert!(settings.set_in_ui_value("graphics", "bloom", enable));
    assert!(settings.graphics.effects.bloom);
    assert!(!settings.graphics.effects.auto_exposure);
    assert!(settings.reset_in_ui_value("graphics", "bloom"));
    assert!(!settings.graphics.effects.bloom);

    assert!(settings.set_in_ui_value(
        "graphics",
        "antialiasing",
        UiValue::Text {
            value: "msaa2".to_string()
        }
    ));
    assert_eq!(settings.graphics.antialiasing, Antialiasing::MsaaTwo);
    assert!(settings.reset_in_ui_value("graphics", "antialiasing"));
    assert_eq!(settings.graphics.antialiasing, Antialiasing::Off);
}

#[test]
fn enum_metadata_carries_the_ui_label() {
    let field = settings_field("graphics", "antialiasing");
    let labels = field
        .documentation
        .values
        .iter()
        .map(repo_tools::config::ValueMeta::display_label)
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
    assert!(field.behavior.config);
    assert_eq!(field.documentation.default, Some("5"));
    assert_eq!(field.binding.legacy_field, Some("fQuestScriptDelayTime"));
    assert_eq!(field.binding.long, None);
    assert_eq!(field.binding.env, None);
}
