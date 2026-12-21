//! Graphics settings components with flattened schema metadata.

use std::path::Path;

use repo_tools::config::clap::{ArgMatches, Command};
use repo_tools::config::{ConfigAudit, ConfigError, FieldMeta, SettingsSchema, UiValue};

use crate::Antialiasing;

/// Anti-aliasing selection for the graphics settings section.
#[derive(Debug, Clone, SettingsSchema)]
struct GraphicsAntialiasing {
    /// Multisample anti-aliasing mode for the 3D scene.
    ///
    /// The retail display option accepts off, 2x, 4x and 8x samples. The
    /// original engine defaults to off; the high and very high presets use
    /// 4x MSAA.
    ///
    /// ```toml
    /// [graphics]
    /// antialiasing = "off"
    /// ```
    #[config(
        value_enum,
        default = Antialiasing::Off,
        ui = "options",
        legacy_field = "iMultiSample"
    )]
    antialiasing: Antialiasing,
}

/// Rendering effect and window controls for the graphics settings section.
#[derive(Debug, Clone, SettingsSchema)]
pub struct GraphicsEffects {
    /// Whether the standalone bloom mode runs.
    ///
    /// Bloom mode adds the bright-pass glow without dynamic auto exposure.
    /// It conflicts with `auto_exposure`: enabling one disables the other.
    /// HDR auto exposure keeps its own image-space bright pass.
    ///
    /// ```toml
    /// [graphics]
    /// bloom = true
    /// auto_exposure = false
    /// ```
    #[config(default = false, ui = "toggle", conflict = ["auto_exposure"])]
    pub bloom: bool,

    /// Whether the engine's HDR image-space auto exposure mode runs.
    ///
    /// This is New Vegas's internal HDR eye adaptation: the average luminance
    /// eases by `1 - eye_adapt_speed^seconds` and scales the scene against the
    /// target luminance. It is not HDR output to a monitor. HDR mode includes
    /// its own image-space bright pass. It conflicts with `bloom`: enabling
    /// one disables the other.
    ///
    /// ```toml
    /// [graphics]
    /// auto_exposure = true
    /// bloom = false
    /// ```
    #[config(default = true, ui = "toggle", conflict = ["bloom"])]
    pub auto_exposure: bool,

    /// Number of exterior cells loaded along each side of the player cell.
    ///
    /// The original engine uses a 5 by 5 window by default. It raises values
    /// below 5 to 5 and rounds even values up to the next odd count, producing
    /// a square window centred on the player cell.
    ///
    /// ```toml
    /// [graphics]
    /// grids_to_load = 5
    /// ```
    #[config(default = 5, in_ui = false, legacy_field = "uGridsToLoad")]
    pub grids_to_load: u32,

    /// Whether weather precipitation models are rendered.
    ///
    /// The retail engine gates the precipitation subsystem on its original
    /// `bPrecipitation` option. Turning it off removes precipitation roots and
    /// hides precipitation while leaving weather, sky and image-space effects
    /// unchanged.
    ///
    /// ```toml
    /// [graphics]
    /// precipitation = false
    /// ```
    #[config(default = true, ui = "toggle", legacy_field = "bPrecipitation")]
    pub precipitation: bool,
}

/// Graphics features for the 3D scene.
#[derive(Debug, Clone, Default)]
pub struct Graphics {
    /// Multisample anti-aliasing mode for the 3D scene.
    pub antialiasing: Antialiasing,

    /// Rendering effect and window controls.
    pub effects: GraphicsEffects,
}

/// Flat TOML section parser combining the graphics setting records.
#[derive(Clone, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct __SettingsSchemaGraphicsFile {
    /// Anti-aliasing keys.
    #[serde(flatten)]
    antialiasing: __SettingsSchemaGraphicsAntialiasingFile,

    /// Effect and window keys.
    #[serde(flatten)]
    effects: __SettingsSchemaGraphicsEffectsFile,
}

/// Flat field metadata in declaration order for the `graphics` settings section.
const GRAPHICS_FIELDS: [repo_tools::config::FieldMeta; 5] = [
    GraphicsAntialiasing::FIELDS[0],
    GraphicsEffects::FIELDS[0],
    GraphicsEffects::FIELDS[1],
    GraphicsEffects::FIELDS[2],
    GraphicsEffects::FIELDS[3],
];

/// Smallest exterior window side the original engine accepts.
const MIN_GRIDS_TO_LOAD: u32 = 5;

composite_section_adapter! {
    Graphics,
    __SettingsSchemaGraphicsFile,
    GRAPHICS_FIELDS,
    antialiasing: GraphicsAntialiasing => antialiasing,
    effects: GraphicsEffects => effects;

    Self {
        antialiasing: antialiasing.antialiasing,
        effects,
    }
}

impl Graphics {
    /// Reads one linked setting value by field key.
    pub fn in_ui_value(&self, field: &str) -> Option<UiValue> {
        GraphicsAntialiasing {
            antialiasing: self.antialiasing,
        }
        .in_ui_value(field)
        .or_else(|| self.effects.in_ui_value(field))
    }

    /// Writes one linked setting value by field key.
    pub fn set_in_ui_value(&mut self, field: &str, value: UiValue) -> bool {
        if field == "antialiasing" {
            let mut antialiasing = GraphicsAntialiasing {
                antialiasing: self.antialiasing,
            };
            let changed = antialiasing.set_in_ui_value(field, value);
            self.antialiasing = antialiasing.antialiasing;

            return changed;
        }

        self.effects.set_in_ui_value(field, value)
    }

    /// Resets one linked setting to its schema default by field key.
    pub fn reset_in_ui_value(&mut self, field: &str) -> bool {
        if field == "antialiasing" {
            let mut antialiasing = GraphicsAntialiasing {
                antialiasing: self.antialiasing,
            };
            let reset = antialiasing.reset_in_ui_value(field);
            self.antialiasing = antialiasing.antialiasing;

            return reset;
        }

        self.effects.reset_in_ui_value(field)
    }

    /// Returns the exterior cell radius around the player cell.
    ///
    /// Applies the original window adjustment: at least five cells per side,
    /// rounded up to an odd count. The radius is half the adjusted side count,
    /// so the default five-cell window has radius two.
    #[must_use]
    pub const fn cell_radius(&self) -> i32 {
        let grids = if self.effects.grids_to_load < MIN_GRIDS_TO_LOAD {
            MIN_GRIDS_TO_LOAD
        } else {
            self.effects.grids_to_load
        };
        let grids = if grids.is_multiple_of(2) {
            grids + 1
        } else {
            grids
        };

        (grids / 2) as i32
    }
}

impl repo_tools::config::DefaultDocument for Graphics {
    fn write_default_document(&self, table: &mut repo_tools::config::toml::Table) {
        let antialiasing = GraphicsAntialiasing {
            antialiasing: self.antialiasing,
        };

        antialiasing.write_default_document(table);
        self.effects.write_default_document(table);
    }
}
