use openfnv_ui::settings::field_page;
use repo_tools::config::{
    FieldBehavior, FieldBinding, FieldDocumentation, FieldMeta, FieldUi, SectionMeta, UiControl,
    UiOverride,
};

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
    assert_eq!(page.controls[0].presentation.label(), "Antialiasing");
    assert_eq!(page.controls[0].kind, antialiasing_control_kind());
    assert_eq!(page.controls[1].presentation.label(), "Bloom");
    assert_eq!(page.controls[1].presentation.conflicts(), ["auto_exposure"]);
    assert_eq!(page.controls[1].kind, InGameControlKind::Toggle);
    assert_eq!(page.controls[2].presentation.label(), "Auto Exposure");
    assert_eq!(page.controls[2].presentation.conflicts(), ["bloom"]);
    assert_eq!(page.controls[2].kind, InGameControlKind::Toggle);
    assert_eq!(page.controls[3].presentation.label(), "Precipitation");
    assert_eq!(page.controls[3].kind, InGameControlKind::Toggle);

    let display = settings
        .pages()
        .iter()
        .find(|page| page.title == "Display")
        .expect("display page");
    assert_eq!(display.controls.len(), 1);
    assert_eq!(display.controls[0].presentation.label(), "Vsync");
    assert_eq!(display.controls[0].kind, InGameControlKind::Toggle);
}

fn antialiasing_control_kind() -> InGameControlKind {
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
}

#[test]
fn field_overrides_change_hidden_and_moved_pages() {
    let section = SectionMeta {
        key: "graphics",
        docs: "",
        fields: &[],
        children: &[],
        in_ui: Some("Graphics"),
        ui: Some(UiControl::Toggle),
        range: None,
    };
    let field = |override_value| FieldMeta {
        binding: FieldBinding {
            key: "value",
            long: None,
            short: None,
            env: None,
            legacy_field: None,
        },
        behavior: FieldBehavior {
            config: true,
            required: false,
            implicit: false,
            conflicts: &[],
        },
        documentation: FieldDocumentation {
            docs: "",
            default: None,
            values: &[],
        },
        in_app: FieldUi {
            control: None,
            range: None,
            format: None,
            placement: override_value,
        },
    };

    assert_eq!(field_page(&section, &field(None)), Some("Graphics"));
    assert_eq!(field_page(&section, &field(Some(UiOverride::Hide))), None);
    assert_eq!(
        field_page(&section, &field(Some(UiOverride::Page { page: "Display" }))),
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
        openfnv_settings::Antialiasing::MsaaEight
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
    assert!(settings.settings().graphics.effects.bloom);
    assert!(!settings.settings().graphics.effects.auto_exposure);
    auto_exposure.apply(&mut settings, None);
    assert!(settings.settings().graphics.effects.auto_exposure);
    assert!(!settings.settings().graphics.effects.bloom);
}
