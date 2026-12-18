use openfnv_config::{FieldMeta, InGameOverride, SectionMeta, UiControl};
use openfnv_ui::settings::field_page;

use super::*;

#[test]
fn linked_sections_build_the_display_and_graphics_pages() {
    let settings = InGameSettings::from_sections(openfnv_settings::Settings::SECTIONS);
    let page = settings
        .pages()
        .iter()
        .find(|page| page.title == "Graphics")
        .expect("graphics page");
    assert_eq!(page.controls.len(), 4);
    assert_eq!(page.controls[0].label, "Antialiasing");
    assert_eq!(
        page.controls[0].kind,
        InGameControlKind::Options {
            options: vec![
                InGameOption {
                    label: "Off".to_string(),
                    value: "off".to_string(),
                },
                InGameOption {
                    label: "2x".to_string(),
                    value: "msaa2".to_string(),
                },
                InGameOption {
                    label: "4x".to_string(),
                    value: "msaa4".to_string(),
                },
                InGameOption {
                    label: "8x".to_string(),
                    value: "msaa8".to_string(),
                },
            ],
        }
    );
    assert_eq!(page.controls[1].label, "Bloom");
    assert_eq!(page.controls[1].conflicts, ["auto_exposure"]);
    assert_eq!(page.controls[1].kind, InGameControlKind::Toggle);
    assert_eq!(page.controls[2].label, "Auto Exposure");
    assert_eq!(page.controls[2].conflicts, ["bloom"]);
    assert_eq!(page.controls[2].kind, InGameControlKind::Toggle);
    assert_eq!(page.controls[3].label, "Precipitation");
    assert_eq!(page.controls[3].kind, InGameControlKind::Toggle);

    let display = settings
        .pages()
        .iter()
        .find(|page| page.title == "Display")
        .expect("display page");
    assert_eq!(display.controls.len(), 1);
    assert_eq!(display.controls[0].label, "Vsync");
    assert_eq!(display.controls[0].kind, InGameControlKind::Toggle);
}

#[test]
fn field_overrides_change_hidden_and_moved_pages() {
    let section = SectionMeta {
        key: "graphics",
        docs: "",
        fields: &[],
        in_game: Some("Graphics"),
        ui: Some(UiControl::Toggle),
        range: None,
    };
    let field = |override_value| FieldMeta {
        key: "value",
        long: None,
        short: None,
        env: None,
        ini_field: None,
        conflicts: &[],
        docs: "",
        required: false,
        default: None,
        values: &[],
        config: true,
        implicit: false,
        ui: None,
        range: None,
        format: None,
        in_game: override_value,
    };

    assert_eq!(field_page(&section, &field(None)), Some("Graphics"));
    assert_eq!(
        field_page(&section, &field(Some(InGameOverride::Hide))),
        None
    );
    assert_eq!(
        field_page(
            &section,
            &field(Some(InGameOverride::Page { page: "Display" }))
        ),
        Some("Display")
    );
}

#[test]
fn in_game_control_applies_and_reports_the_live_value() {
    let mut settings = RenderSettings::new(openfnv_settings::Settings::default());
    let antialiasing = InGameSetting {
        section: "graphics",
        field: "antialiasing",
    };
    let vsync = InGameSetting {
        section: "display",
        field: "vsync",
    };

    antialiasing.apply(&mut settings, Some("msaa8"));
    assert_eq!(
        settings.settings().graphics.antialiasing,
        openfnv_settings::Antialiasing::Msaa8
    );
    assert!(antialiasing.is_selected(&settings, Some("msaa8")));
    assert!(!antialiasing.is_selected(&settings, Some("msaa4")));

    vsync.apply(&mut settings, None);
    assert!(!settings.settings().display.vsync);
    assert!(!vsync.is_selected(&settings, None));
    vsync.apply(&mut settings, None);
    assert!(settings.settings().display.vsync);
    assert!(vsync.is_selected(&settings, None));

    let bloom = InGameSetting {
        section: "graphics",
        field: "bloom",
    };
    let auto_exposure = InGameSetting {
        section: "graphics",
        field: "auto_exposure",
    };
    bloom.apply(&mut settings, None);
    assert!(settings.settings().graphics.bloom);
    assert!(!settings.settings().graphics.auto_exposure);
    auto_exposure.apply(&mut settings, None);
    assert!(settings.settings().graphics.auto_exposure);
    assert!(!settings.settings().graphics.bloom);
}
