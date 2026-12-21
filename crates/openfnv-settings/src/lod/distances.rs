//! Distant block and grass load-distance settings.

use repo_tools::config::SettingsSchema;

/// Distant block and grass load-distance settings.
#[derive(Debug, Clone, Copy, SettingsSchema)]
pub struct LodDistances {
    /// Distance within which distant object LOD blocks are kept.
    ///
    /// `[TerrainManager] fBlockLoadDistance` is 125000 in retail.
    #[config(default = 125000.0, legacy_field = "fBlockLoadDistance")]
    pub block_load_distance: f32,

    /// Distance within which distant object LOD blocks use their ordinary model.
    ///
    /// The retail VeryHigh profile sets `fBlockLoadDistanceLow` to 50000;
    /// farther blocks use the high model out to `block_load_distance`.
    #[config(default = 50000.0, legacy_field = "fBlockLoadDistanceLow")]
    pub block_load_distance_low: f32,

    /// Distance within which distant tree LOD blocks are kept.
    ///
    /// The retail VeryHigh profile sets `[TerrainManager] fTreeLoadDistance`
    /// to 40000; `Fallout_default.ini` lists 25000 as its fallback.
    #[config(default = 40000.0, legacy_field = "fTreeLoadDistance")]
    pub tree_load_distance: f32,

    /// Distance where grass begins fading out.
    ///
    /// The retail VeryHigh profile sets `[Grass] fGrassStartFadeDistance`
    /// to 7000.
    #[config(default = 7000.0, legacy_field = "fGrassStartFadeDistance")]
    pub grass_start_fade_distance: f32,

    /// Length of the grass fade-out range in world units.
    ///
    /// `[Grass] fGrassFadeRange` is 1000 in Fallout_default.ini.
    #[config(default = 1000.0, legacy_field = "fGrassFadeRange")]
    pub grass_fade_range: f32,
}
