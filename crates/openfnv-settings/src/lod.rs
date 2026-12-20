//! View-distance and level-of-detail settings with retail provenance.

use repo_tools::config::AgentConfig;

/// Draw distances, object fades and terrain level-of-detail thresholds.
///
/// Defaults reproduce the retail VeryHigh preset used by the recorded oracle
/// profile; the shipped Fallout_default.ini values are noted where they differ.
#[derive(Debug, Clone, Copy, AgentConfig)]
pub struct Lod {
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

    /// Fade-distance multiplier for static objects, doors and activators.
    ///
    /// Matches the retail VeryHigh profile's `fLODFadeOutMultObjects` of 15.
    /// `Fallout_default.ini` lists 5. The engine multiplies each model's
    /// bound-radius range by this value before testing its fade distance.
    #[config(default = 15.0, legacy_field = "fLODFadeOutMultObjects")]
    pub object_fade_multiplier: f32,

    /// Fade-distance multiplier for placed items.
    ///
    /// Matches the retail VeryHigh profile's `fLODFadeOutMultItems` of 15.
    /// `Fallout_default.ini` lists 3.
    #[config(default = 15.0, legacy_field = "fLODFadeOutMultItems")]
    pub item_fade_multiplier: f32,

    /// Fade-distance multiplier for actors.
    ///
    /// Matches the retail VeryHigh profile's `fLODFadeOutMultActors` of 15.
    /// `Fallout_default.ini` lists 6.
    #[config(default = 15.0, legacy_field = "fLODFadeOutMultActors")]
    pub actor_fade_multiplier: f32,

    /// Multiplier turning a model's bound radius into its fade range.
    ///
    /// The retail model loader scales a model's world-bound radius by
    /// `fLODBoundRadiusMult`, 10, before applying the fade range.
    #[config(default = 10.0, legacy_field = "fLODBoundRadiusMult")]
    pub bound_radius_multiplier: f32,

    /// Fraction of a model's fade range where its fade begins.
    ///
    /// The retail model loader sets the near fade distance to the fade range
    /// times `fLODFadeOutPercent`, 0.6, and the far distance to the range.
    #[config(default = 0.6, legacy_field = "fLODFadeOutPercent")]
    pub fade_out_percent: f32,

    /// Smallest allowed near fade distance in world units.
    ///
    /// `iFadeNodeMinNearDistance` defaults to 500 in the retail INI and raises
    /// smaller near distances, with a far distance of at least twice it.
    #[config(default = 500.0, legacy_field = "iFadeNodeMinNearDistance")]
    pub minimum_near_distance: f32,

    /// Fade target above which a node starts fading in.
    ///
    /// `fFadeInThreshold` is 0.7 in Fallout_default.ini.
    #[config(default = 0.7, legacy_field = "fFadeInThreshold")]
    pub fade_in_threshold: f32,

    /// Fade target below which a node starts fading out.
    ///
    /// `fFadeOutThreshold` is 0.3 in Fallout_default.ini.
    #[config(default = 0.3, legacy_field = "fFadeOutThreshold")]
    pub fade_out_threshold: f32,

    /// Seconds a large faded object takes to reach full visibility.
    ///
    /// The retail engine's `fFadeInTime` defaults to 1.2 seconds. The shipped
    /// INI misspells the key as `fFadeInTimet`, so the engine default applies.
    #[config(default = 1.2, legacy_field = "fFadeInTime")]
    pub fade_in_seconds: f32,

    /// Seconds a large faded object takes to fade out completely.
    ///
    /// `fFadeOutTime` is 2.0 seconds in Fallout_default.ini.
    #[config(default = 2.0, legacy_field = "fFadeOutTime")]
    pub fade_out_seconds: f32,

    /// Scale applied to near and far fade distances.
    ///
    /// `fDistanceMultiplier` is 1 in Fallout_default.ini.
    #[config(default = 1.0, legacy_field = "fDistanceMultiplier")]
    pub fade_distance_multiplier: f32,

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Settings;

    /// Returns one field from the generated `lod` settings section.
    fn lod_field(key: &str) -> &'static repo_tools::config::FieldMeta {
        let section = Settings::SECTIONS
            .iter()
            .find(|section| section.key == "lod")
            .expect("lod section");

        section
            .fields
            .iter()
            .find(|field| field.key == key)
            .expect("lod field")
    }

    #[test]
    fn defaults_match_the_recorded_retail_profile() {
        let lod = Lod::default();

        assert_eq!(lod.split_distance_multiplier, 1.5);
        assert_eq!(lod.morph_start_distance_multiplier, 0.7);
        assert_eq!(lod.morph_end_distance_multiplier, 0.65);
        assert!(lod.display_lod_land);
        assert!(lod.display_lod_buildings);
        assert!(lod.use_distant_object_blocks);
        assert_eq!(lod.land_drop_amount, 230.0);
        assert_eq!(lod.terrain_texture_fade_millis, 1000);
        assert!(lod.keep_low_detail_terrain);
        assert_eq!(lod.object_fade_multiplier, 15.0);
        assert_eq!(lod.item_fade_multiplier, 15.0);
        assert_eq!(lod.actor_fade_multiplier, 15.0);
        assert_eq!(lod.bound_radius_multiplier, 10.0);
        assert_eq!(lod.fade_out_percent, 0.6);
        assert_eq!(lod.minimum_near_distance, 500.0);
        assert_eq!(lod.fade_in_threshold, 0.7);
        assert_eq!(lod.fade_out_threshold, 0.3);
        assert_eq!(lod.fade_in_seconds, 1.2);
        assert_eq!(lod.fade_out_seconds, 2.0);
        assert_eq!(lod.fade_distance_multiplier, 1.0);
        assert_eq!(lod.block_load_distance, 125_000.0);
        assert_eq!(lod.block_load_distance_low, 50_000.0);
        assert_eq!(lod.tree_load_distance, 40_000.0);
        assert_eq!(lod.grass_start_fade_distance, 7_000.0);
        assert_eq!(lod.grass_fade_range, 1_000.0);
    }

    #[test]
    fn schema_records_retail_ini_names() {
        assert_eq!(
            lod_field("split_distance_multiplier").legacy_field,
            Some("fSplitDistanceMult")
        );
        assert_eq!(
            lod_field("object_fade_multiplier").legacy_field,
            Some("fLODFadeOutMultObjects")
        );
        assert_eq!(
            lod_field("item_fade_multiplier").legacy_field,
            Some("fLODFadeOutMultItems")
        );
        assert_eq!(
            lod_field("actor_fade_multiplier").legacy_field,
            Some("fLODFadeOutMultActors")
        );
        assert_eq!(
            lod_field("block_load_distance_low").legacy_field,
            Some("fBlockLoadDistanceLow")
        );
        assert_eq!(
            lod_field("grass_start_fade_distance").legacy_field,
            Some("fGrassStartFadeDistance")
        );
    }

    #[test]
    fn schema_records_retail_terrain_lod_names() {
        assert_eq!(
            lod_field("display_lod_land").legacy_field,
            Some("bDisplayLODLand")
        );
        assert_eq!(
            lod_field("display_lod_buildings").legacy_field,
            Some("bDisplayLODBuildings")
        );
        assert_eq!(
            lod_field("use_distant_object_blocks").legacy_field,
            Some("bUseDistantObjectBlocks")
        );
        assert_eq!(
            lod_field("land_drop_amount").legacy_field,
            Some("fLODLandDropAmount")
        );
        assert_eq!(
            lod_field("terrain_texture_fade_millis").legacy_field,
            Some("uTerrainTextureFadeTime")
        );
        assert_eq!(
            lod_field("keep_low_detail_terrain").legacy_field,
            Some("bKeepLowDetailTerrain")
        );
    }
}
