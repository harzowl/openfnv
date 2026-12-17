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
    assert_eq!(settings(Antialiasing::Msaa2, true).msaa(), Msaa::Sample2);
    assert_eq!(settings(Antialiasing::Msaa4, true).msaa(), Msaa::Sample4);
    assert_eq!(settings(Antialiasing::Msaa8, true).msaa(), Msaa::Sample8);
}

#[test]
fn vsync_maps_to_present_modes() {
    assert!(RenderSettings::default().settings().display.vsync);
    assert_eq!(
        RenderSettings::default().present_mode(),
        PresentMode::AutoVsync
    );
    assert_eq!(
        settings(Antialiasing::Msaa4, false).present_mode(),
        PresentMode::AutoNoVsync
    );
}

#[test]
fn transparency_coverage_follows_msaa() {
    assert!(!RenderSettings::default().transparency_coverage());
    assert!(!settings(Antialiasing::Off, true).transparency_coverage());
    assert!(settings(Antialiasing::Msaa2, true).transparency_coverage());
    assert!(settings(Antialiasing::Msaa4, true).transparency_coverage());
    assert!(settings(Antialiasing::Msaa8, true).transparency_coverage());
}

#[test]
fn in_game_values_round_trip_through_the_loaded_settings() {
    let mut render = RenderSettings::default();
    assert_eq!(
        render.in_game_value("graphics", "antialiasing"),
        Some(InGameValue::Text {
            value: "off".to_string(),
        })
    );
    assert!(render.set_in_game_value(
        "graphics",
        "antialiasing",
        InGameValue::Text {
            value: "msaa8".to_string(),
        }
    ));
    assert_eq!(render.settings().graphics.antialiasing, Antialiasing::Msaa8);
}
