//! Terrain level-of-detail settings.

use repo_tools::config::SettingsSchema;

/// Terrain level-of-detail split, morph and display settings.
#[derive(Debug, Clone, Copy, SettingsSchema)]
pub struct LodTerrain {
    /// Corner-radius multiplier used to split terrain LOD nodes.
    ///
    /// A terrain LOD node splits while the view is nearer than its corner
    /// radius times this value. The retail VeryHigh profile sets
    /// `fSplitDistanceMult` to 1.5; `Fallout_default.ini` lists 0.75.
    #[config(default = 1.5, legacy_field = "fSplitDistanceMult")]
    pub split_distance_multiplier: f32,

    /// Parent-radius start distance for terrain LOD geomorphing.
    ///
    /// Geomorphing reaches its zero factor at the parent's radius times this
    /// value. The retail engine defaults `fMorphStartDistanceMult` to 0.7.
    #[config(default = 0.7, legacy_field = "fMorphStartDistanceMult")]
    pub morph_start_distance_multiplier: f32,

    /// Parent-radius end distance for terrain LOD geomorphing.
    ///
    /// Geomorphing remains at one closer than the parent's radius times this
    /// value. The retail engine defaults `fMorphEndDistanceMult` to 0.65.
    #[config(default = 0.65, legacy_field = "fMorphEndDistanceMult")]
    pub morph_end_distance_multiplier: f32,

    /// Whether distant terrain LOD geometry is displayed.
    ///
    /// `bDisplayLODLand` is 1 in Fallout_default.ini. Turning it off retires
    /// terrain LOD chunks while leaving distant object blocks under their own
    /// controls.
    #[config(default = true, legacy_field = "bDisplayLODLand")]
    pub display_lod_land: bool,

    /// Whether distant object block geometry is displayed.
    ///
    /// `bDisplayLODBuildings` is 1 in the effective Fallout_default.ini
    /// `[LOD]` section and disables distant object blocks when cleared.
    #[config(default = true, legacy_field = "bDisplayLODBuildings")]
    pub display_lod_buildings: bool,

    /// Whether distant object blocks are loaded instead of ordinary object LOD.
    ///
    /// `bUseDistantObjectBlocks` is 1 in Fallout_default.ini `[TerrainManager]`
    /// and gates the merged level-4 distant-object block stream.
    #[config(default = true, legacy_field = "bUseDistantObjectBlocks")]
    pub use_distant_object_blocks: bool,

    /// Vertical drop in world units applied to terrain LOD inside the detail range.
    ///
    /// `fLODLandDropAmount` is 230 in Fallout_default.ini and arrives in the
    /// distant-land shader as `GeomorphParams.y`.
    #[config(default = 230.0, legacy_field = "fLODLandDropAmount")]
    pub land_drop_amount: f32,

    /// Milliseconds a terrain LOD quarter takes to fade from its parent's maps.
    ///
    /// The retail engine default for `uTerrainTextureFadeTime` is 1000 ms.
    #[config(default = 1000, legacy_field = "uTerrainTextureFadeTime")]
    pub terrain_texture_fade_millis: u32,

    /// Whether low-detail terrain nodes retained outside the active window stay resident.
    ///
    /// The retail engine default for `bKeepLowDetailTerrain` is enabled.
    #[config(default = true, legacy_field = "bKeepLowDetailTerrain")]
    pub keep_low_detail_terrain: bool,
}
