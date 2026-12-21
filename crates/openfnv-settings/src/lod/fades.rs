//! Object, item and actor fade settings.

use repo_tools::config::SettingsSchema;

/// Object, item and actor level-of-detail fade settings.
#[derive(Debug, Clone, Copy, SettingsSchema)]
pub struct LodFades {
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
}
