//! Runtime game-setting lookup and console assignment.

use openfnv_data::{GameSetting, GameSettingValue};

use crate::world::World;

/// Canonical editor ID of one updated game setting.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameSettingEditorId {
    /// Canonical editor ID stored on the matched setting.
    pub editor_id: String,
}

impl std::fmt::Display for GameSettingEditorId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.editor_id.as_str())
    }
}

/// Outcome of assigning text to one loaded game setting.
#[derive(Debug, Clone, PartialEq)]
pub enum GameSettingChange {
    /// The setting existed and was updated with this typed value.
    Updated {
        /// Canonical editor ID stored on the matched setting.
        editor_id: GameSettingEditorId,

        /// Typed replacement written into the record.
        value: GameSettingValue,
    },

    /// No loaded game setting has that editor ID.
    NotFound,

    /// The setting type has no scalar assignment representation.
    Unsupported,
}

impl World {
    /// Returns one mutable game setting by editor ID, falling back to ASCII case-insensitive lookup.
    pub fn game_setting_mut(&mut self, editor_id: &str) -> Option<&mut GameSetting> {
        if self.global_store.game_settings.contains_key(editor_id) {
            return self.global_store.game_settings.get_mut(editor_id);
        }

        let key = self
            .global_store
            .game_settings
            .keys()
            .find(|key| key.eq_ignore_ascii_case(editor_id))?
            .clone();

        self.global_store.game_settings.get_mut(&key)
    }

    /// Returns one typed game-setting value by editor ID.
    #[must_use]
    pub fn game_setting_value(&self, editor_id: &str) -> Option<GameSettingValue> {
        let setting = self.game_setting(editor_id).or_else(|| {
            self.global_store
                .game_settings
                .iter()
                .find(|(key, _)| key.eq_ignore_ascii_case(editor_id))
                .map(|(_, setting)| setting)
        })?;

        setting.value()
    }

    /// Parses console text according to the loaded setting's type and writes it.
    pub fn assign_game_setting(&mut self, editor_id: &str, text: &str) -> GameSettingChange {
        let Some(setting) = self.game_setting_mut(editor_id) else {
            return GameSettingChange::NotFound;
        };

        let Some(editor_id) = setting.editor_id.clone() else {
            return GameSettingChange::Unsupported;
        };

        match setting.assign_text(text) {
            Some(value) => GameSettingChange::Updated {
                editor_id: GameSettingEditorId { editor_id },
                value,
            },
            None => GameSettingChange::Unsupported,
        }
    }
}
