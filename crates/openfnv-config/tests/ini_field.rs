//! Original INI name metadata tests.

use openfnv_config::OpenFnvConfig;

#[derive(Debug, OpenFnvConfig)]
#[config(prefix = "OPENFNV", file = "ini-value-test.toml", title = "IniValue")]
struct Settings {
    /// Gameplay tuning values.
    #[config(section)]
    game: Game,
}

#[derive(Debug, OpenFnvConfig)]
struct Game {
    /// A renamed setting with the original INI name recorded.
    #[config(default = 3, default_text = "3", ini_field = "fSomeSettingFromINI")]
    custom_named_setting: i32,
}

#[test]
fn schema_metadata_and_reference_include_the_original_ini_name() {
    let game = Settings::SECTIONS
        .iter()
        .find(|section| section.key == "game")
        .expect("game section");
    let field = game
        .fields
        .iter()
        .find(|field| field.key == "custom_named_setting")
        .expect("field");

    assert_eq!(field.ini_field, Some("fSomeSettingFromINI"));

    let settings = Settings {
        game: Game {
            custom_named_setting: 3,
        },
    };
    assert_eq!(settings.game.custom_named_setting, 3);

    let markdown = Settings::markdown();

    assert!(
        markdown.contains("- Original INI: `fSomeSettingFromINI`"),
        "{markdown}"
    );
    assert!(
        markdown.contains("### `game.custom_named_setting`"),
        "{markdown}"
    );
}
