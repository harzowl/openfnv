use super::*;
use openfnv_settings::Antialiasing;

fn settings(antialiasing: Antialiasing, vsync: bool) -> RenderSettings {
    let mut settings = Settings::default();
    settings.graphics.antialiasing = antialiasing;
    settings.display.vsync = vsync;

    RenderSettings::new(settings)
}

#[test]
fn maps_antialiasing_choices_to_bevy_msaa() {
    assert_eq!(RenderSettings::default().msaa(), Msaa::Off);
    assert_eq!(settings(Antialiasing::Off, true).msaa(), Msaa::Off);
    assert_eq!(settings(Antialiasing::MsaaTwo, true).msaa(), Msaa::Sample2);
    assert_eq!(settings(Antialiasing::MsaaFour, true).msaa(), Msaa::Sample4);
    assert_eq!(
        settings(Antialiasing::MsaaEight, true).msaa(),
        Msaa::Sample8
    );
}

#[test]
fn vsync_maps_to_present_modes() {
    assert!(RenderSettings::default().settings().display.vsync);
    assert_eq!(
        RenderSettings::default().present_mode(),
        PresentMode::AutoVsync
    );
    assert_eq!(
        settings(Antialiasing::MsaaFour, false).present_mode(),
        PresentMode::AutoNoVsync
    );
}

#[test]
fn transparency_coverage_follows_msaa() {
    assert!(!RenderSettings::default().transparency_coverage());
    assert!(!settings(Antialiasing::Off, true).transparency_coverage());
    assert!(settings(Antialiasing::MsaaTwo, true).transparency_coverage());
    assert!(settings(Antialiasing::MsaaFour, true).transparency_coverage());
    assert!(settings(Antialiasing::MsaaEight, true).transparency_coverage());
}

#[test]
fn refresh_restores_the_loaded_or_last_saved_settings_view() {
    let mut loaded = Settings::default();
    loaded.gameplay.quest_script_delay = 8.0;

    let mut render = RenderSettings::new(loaded);
    render.settings_mut().gameplay.quest_script_delay = 12.0;

    render.refresh_settings();
    assert!((render.settings().gameplay.quest_script_delay - 8.0).abs() < f32::EPSILON);

    render.settings_mut().debug.move_speed = 420.0;
    render.save_settings();
    render.settings_mut().debug.move_speed = 500.0;
    render.refresh_settings();
    assert!((render.settings().debug.move_speed - 420.0).abs() < f32::EPSILON);
}

#[test]
fn in_ui_values_round_trip_through_the_loaded_settings() {
    let mut render = RenderSettings::default();
    assert_eq!(
        render.in_ui_value("graphics", "antialiasing"),
        Some(UiValue::Text {
            value: "off".to_string(),
        })
    );
    assert!(render.set_in_ui_value(
        "graphics",
        "antialiasing",
        UiValue::Text {
            value: "msaa8".to_string(),
        }
    ));
    assert_eq!(
        render.settings().graphics.antialiasing,
        Antialiasing::MsaaEight
    );
}
