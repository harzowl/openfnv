//! OpenFNV TOML settings.

use std::collections::BTreeMap;

use openfnv_game::DEFAULT_RADIUS as DEFAULT_RING_RADIUS;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use toml::Value;

/// Default window width.
const DEFAULT_WIDTH: u32 = 1280;

/// Default window height.
const DEFAULT_HEIGHT: u32 = 720;

/// Default master volume.
const DEFAULT_MASTER: f32 = 1.0;

/// Default music volume.
const DEFAULT_MUSIC: f32 = 0.6;

/// Default effects volume.
const DEFAULT_EFFECTS: f32 = 1.0;

/// Default voice volume.
const DEFAULT_VOICE: f32 = 0.6;

/// Default difficulty.
const DEFAULT_DIFFICULTY: u8 = 2;

/// Default mouse sensitivity.
const DEFAULT_SENSITIVITY: f32 = 0.002;

/// Resolved OpenFNV settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SettingsConfig {
    /// Language token.
    pub language: String,

    /// Display settings.
    pub display: DisplaySettings,

    /// Audio settings.
    pub audio: AudioSettings,

    /// Gameplay settings.
    pub gameplay: GameplaySettings,

    /// Input settings.
    pub input: InputSettings,

    /// Archive settings.
    pub archives: ArchiveSettings,

    /// World streaming settings.
    pub world: WorldSettings,

    /// Unknown top-level settings keys.
    #[serde(flatten)]
    pub unknown: BTreeMap<String, Value>,
}

/// Display settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DisplaySettings {
    /// Window width.
    pub width: u32,

    /// Window height.
    pub height: u32,

    /// Fullscreen.
    pub fullscreen: bool,

    /// Vertical sync.
    pub vsync: bool,

    /// Adapter index.
    pub adapter: u32,

    /// Unknown keys.
    #[serde(flatten)]
    pub unknown: BTreeMap<String, Value>,
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            fullscreen: false,
            vsync: true,
            adapter: 0,
            unknown: BTreeMap::new(),
        }
    }
}

/// Audio settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioSettings {
    /// Master volume.
    pub master: f32,

    /// Music volume.
    pub music: f32,

    /// Effects volume.
    pub effects: f32,

    /// Voice volume.
    pub voice: f32,

    /// Unknown keys.
    #[serde(flatten)]
    pub unknown: BTreeMap<String, Value>,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            master: DEFAULT_MASTER,
            music: DEFAULT_MUSIC,
            effects: DEFAULT_EFFECTS,
            voice: DEFAULT_VOICE,
            unknown: BTreeMap::new(),
        }
    }
}

/// Gameplay settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GameplaySettings {
    /// Difficulty.
    pub difficulty: u8,

    /// Frame clamp.
    pub fps_clamp: u32,

    /// Global time multiplier.
    pub time_multiplier: f32,

    /// Unknown keys.
    #[serde(flatten)]
    pub unknown: BTreeMap<String, Value>,
}

impl Default for GameplaySettings {
    fn default() -> Self {
        Self {
            difficulty: DEFAULT_DIFFICULTY,
            fps_clamp: 0,
            time_multiplier: 1.0,
            unknown: BTreeMap::new(),
        }
    }
}

/// Input settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct InputSettings {
    /// Mouse sensitivity in radians per pixel.
    pub mouse_sensitivity: f32,

    /// Invert the vertical axis.
    pub invert_y: bool,

    /// Unknown keys.
    #[serde(flatten)]
    pub unknown: BTreeMap<String, Value>,
}

impl Default for InputSettings {
    fn default() -> Self {
        Self {
            mouse_sensitivity: DEFAULT_SENSITIVITY,
            invert_y: false,
            unknown: BTreeMap::new(),
        }
    }
}

impl Default for SettingsConfig {
    fn default() -> Self {
        Self {
            language: "english".to_string(),
            display: DisplaySettings::default(),
            audio: AudioSettings::default(),
            gameplay: GameplaySettings::default(),
            input: InputSettings::default(),
            archives: ArchiveSettings::default(),
            world: WorldSettings::default(),
            unknown: BTreeMap::new(),
        }
    }
}

/// World streaming settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WorldSettings {
    /// Radius of the full-detail cell ring, in cells.
    pub ring_radius: i32,

    /// Unknown keys.
    #[serde(flatten)]
    pub unknown: BTreeMap<String, Value>,
}

impl Default for WorldSettings {
    fn default() -> Self {
        Self {
            ring_radius: DEFAULT_RING_RADIUS,
            unknown: BTreeMap::new(),
        }
    }
}

/// Archive settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ArchiveSettings {
    /// Whether a loose file wins over an archive entry.
    pub loose_override: bool,

    /// Unknown keys.
    #[serde(flatten)]
    pub unknown: BTreeMap<String, Value>,
}

impl Default for ArchiveSettings {
    fn default() -> Self {
        Self {
            loose_override: true,
            unknown: BTreeMap::new(),
        }
    }
}

impl SettingsConfig {
    /// Returns warnings for unknown keys.
    #[must_use]
    pub fn warnings(&self) -> Vec<String> {
        let mut warnings = Vec::new();

        for key in self.unknown.keys() {
            warnings.push(format!("unknown settings key `{key}`"));
        }

        for key in self.display.unknown.keys() {
            warnings.push(format!("unknown display key `{key}`"));
        }

        for key in self.audio.unknown.keys() {
            warnings.push(format!("unknown audio key `{key}`"));
        }

        for key in self.gameplay.unknown.keys() {
            warnings.push(format!("unknown gameplay key `{key}`"));
        }

        for key in self.input.unknown.keys() {
            warnings.push(format!("unknown input key `{key}`"));
        }

        for key in self.archives.unknown.keys() {
            warnings.push(format!("unknown archive key `{key}`"));
        }

        for key in self.world.unknown.keys() {
            warnings.push(format!("unknown world key `{key}`"));
        }

        warnings
    }

    /// Returns a stable SHA-256 of the resolved settings.
    #[must_use]
    pub fn hash(&self) -> String {
        let text = toml::to_string(self).unwrap_or_default();
        format!("sha256:{:x}", Sha256::digest(text.as_bytes()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_stable() {
        let settings = SettingsConfig::default();

        assert_eq!(settings.display.width, DEFAULT_WIDTH);
        assert_eq!(settings.audio.master, DEFAULT_MASTER);
        assert_eq!(settings.gameplay.difficulty, DEFAULT_DIFFICULTY);
        assert!(settings.warnings().is_empty());
        assert!(settings.hash().starts_with("sha256:"));
    }

    #[test]
    fn unknown_keys_warn_once() {
        let text = "[display]\nwidth = 1920\nfuture = 1\n[audio]\nmusic = 0.5\n";
        let settings: SettingsConfig = toml::from_str(text).expect("settings");

        assert_eq!(settings.display.width, 1920);
        assert_eq!(settings.audio.music, 0.5);
        assert_eq!(settings.warnings(), vec!["unknown display key `future`"]);
    }

    #[test]
    fn the_hash_changes_with_a_value() {
        let mut first = SettingsConfig::default();
        let mut second = SettingsConfig::default();
        second.audio.music = 0.1;

        assert_ne!(first.hash(), second.hash());
        first.audio.music = 0.1;
        assert_eq!(first.hash(), second.hash());
    }
}
