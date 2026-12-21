//! View-distance and level-of-detail settings with retail provenance.

mod distances;
mod fades;
mod terrain;

use std::path::Path;

use repo_tools::config::clap::{ArgMatches, Command};
use repo_tools::config::{ConfigAudit, ConfigError, FieldMeta, UiValue};
use serde::Deserialize;

use distances::__SettingsSchemaLodDistancesFile;
pub use distances::LodDistances;
use fades::__SettingsSchemaLodFadesFile;
pub use fades::LodFades;
use terrain::__SettingsSchemaLodTerrainFile;
pub use terrain::LodTerrain;

/// Draw distances, object fades and terrain level-of-detail thresholds.
///
/// Defaults reproduce the retail VeryHigh preset used by the recorded oracle
/// profile; the shipped Fallout_default.ini values are noted where they differ.
#[derive(Debug, Clone, Copy, Default)]
pub struct Lod {
    /// Terrain LOD split, morph and display settings.
    pub terrain: LodTerrain,

    /// Object, item and actor fade settings.
    pub fades: LodFades,

    /// Distant block and grass load distances.
    pub distances: LodDistances,
}

/// Flat TOML section parser combining the three level-of-detail records.
#[derive(Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct __SettingsSchemaLodFile {
    /// Terrain level-of-detail keys.
    #[serde(flatten)]
    terrain: __SettingsSchemaLodTerrainFile,

    /// Fade keys.
    #[serde(flatten)]
    fades: __SettingsSchemaLodFadesFile,

    /// Distant load-distance keys.
    #[serde(flatten)]
    distances: __SettingsSchemaLodDistancesFile,
}

/// Flat field metadata in declaration order for the `lod` settings section.
const LOD_FIELDS: [FieldMeta; 25] = [
    LodTerrain::FIELDS[0],
    LodTerrain::FIELDS[1],
    LodTerrain::FIELDS[2],
    LodTerrain::FIELDS[3],
    LodTerrain::FIELDS[4],
    LodTerrain::FIELDS[5],
    LodTerrain::FIELDS[6],
    LodTerrain::FIELDS[7],
    LodTerrain::FIELDS[8],
    LodFades::FIELDS[0],
    LodFades::FIELDS[1],
    LodFades::FIELDS[2],
    LodFades::FIELDS[3],
    LodFades::FIELDS[4],
    LodFades::FIELDS[5],
    LodFades::FIELDS[6],
    LodFades::FIELDS[7],
    LodFades::FIELDS[8],
    LodFades::FIELDS[9],
    LodFades::FIELDS[10],
    LodDistances::FIELDS[0],
    LodDistances::FIELDS[1],
    LodDistances::FIELDS[2],
    LodDistances::FIELDS[3],
    LodDistances::FIELDS[4],
];

composite_section_adapter! {
    Lod,
    __SettingsSchemaLodFile,
    LOD_FIELDS,
    terrain: LodTerrain => terrain,
    fades: LodFades => fades,
    distances: LodDistances => distances;

    Self {
        terrain,
        fades,
        distances,
    }
}

impl Lod {
    /// Reads one linked setting value by field key.
    pub fn in_ui_value(&self, field: &str) -> Option<UiValue> {
        self.terrain
            .in_ui_value(field)
            .or_else(|| self.fades.in_ui_value(field))
            .or_else(|| self.distances.in_ui_value(field))
    }

    /// Writes one linked setting value by field key.
    pub fn set_in_ui_value(&mut self, field: &str, value: UiValue) -> bool {
        if self.terrain.in_ui_value(field).is_some() {
            return self.terrain.set_in_ui_value(field, value);
        }

        if self.fades.in_ui_value(field).is_some() {
            return self.fades.set_in_ui_value(field, value);
        }

        self.distances.set_in_ui_value(field, value)
    }

    /// Resets one linked setting to its schema default by field key.
    pub fn reset_in_ui_value(&mut self, field: &str) -> bool {
        if self.terrain.in_ui_value(field).is_some() {
            return self.terrain.reset_in_ui_value(field);
        }

        if self.fades.in_ui_value(field).is_some() {
            return self.fades.reset_in_ui_value(field);
        }

        self.distances.reset_in_ui_value(field)
    }
}

impl repo_tools::config::DefaultDocument for Lod {
    fn write_default_document(&self, table: &mut repo_tools::config::toml::Table) {
        self.terrain.write_default_document(table);
        self.fades.write_default_document(table);
        self.distances.write_default_document(table);
    }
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
            .find(|field| field.binding.key == key)
            .expect("lod field")
    }

    #[test]
    fn defaults_match_the_recorded_retail_profile() {
        let lod = Lod::default();

        assert_eq!(lod.terrain.split_distance_multiplier, 1.5);
        assert_eq!(lod.terrain.morph_start_distance_multiplier, 0.7);
        assert_eq!(lod.terrain.morph_end_distance_multiplier, 0.65);
        assert!(lod.terrain.display_lod_land);
        assert!(lod.terrain.display_lod_buildings);
        assert!(lod.terrain.use_distant_object_blocks);
        assert_eq!(lod.terrain.land_drop_amount, 230.0);
        assert_eq!(lod.terrain.terrain_texture_fade_millis, 1000);
        assert!(lod.terrain.keep_low_detail_terrain);
        assert_eq!(lod.fades.object_fade_multiplier, 15.0);
        assert_eq!(lod.fades.item_fade_multiplier, 15.0);
        assert_eq!(lod.fades.actor_fade_multiplier, 15.0);
        assert_eq!(lod.fades.bound_radius_multiplier, 10.0);
        assert_eq!(lod.fades.fade_out_percent, 0.6);
        assert_eq!(lod.fades.minimum_near_distance, 500.0);
        assert_eq!(lod.fades.fade_in_threshold, 0.7);
        assert_eq!(lod.fades.fade_out_threshold, 0.3);
        assert_eq!(lod.fades.fade_in_seconds, 1.2);
        assert_eq!(lod.fades.fade_out_seconds, 2.0);
        assert_eq!(lod.fades.fade_distance_multiplier, 1.0);
        assert_eq!(lod.distances.block_load_distance, 125_000.0);
        assert_eq!(lod.distances.block_load_distance_low, 50_000.0);
        assert_eq!(lod.distances.tree_load_distance, 40_000.0);
        assert_eq!(lod.distances.grass_start_fade_distance, 7_000.0);
        assert_eq!(lod.distances.grass_fade_range, 1_000.0);
    }

    #[test]
    fn schema_records_retail_ini_names() {
        assert_eq!(
            lod_field("split_distance_multiplier").binding.legacy_field,
            Some("fSplitDistanceMult")
        );
        assert_eq!(
            lod_field("object_fade_multiplier").binding.legacy_field,
            Some("fLODFadeOutMultObjects")
        );
        assert_eq!(
            lod_field("item_fade_multiplier").binding.legacy_field,
            Some("fLODFadeOutMultItems")
        );
        assert_eq!(
            lod_field("actor_fade_multiplier").binding.legacy_field,
            Some("fLODFadeOutMultActors")
        );
        assert_eq!(
            lod_field("block_load_distance_low").binding.legacy_field,
            Some("fBlockLoadDistanceLow")
        );
        assert_eq!(
            lod_field("grass_start_fade_distance").binding.legacy_field,
            Some("fGrassStartFadeDistance")
        );
    }

    #[test]
    fn schema_records_retail_terrain_lod_names() {
        assert_eq!(
            lod_field("display_lod_land").binding.legacy_field,
            Some("bDisplayLODLand")
        );
        assert_eq!(
            lod_field("display_lod_buildings").binding.legacy_field,
            Some("bDisplayLODBuildings")
        );
        assert_eq!(
            lod_field("use_distant_object_blocks").binding.legacy_field,
            Some("bUseDistantObjectBlocks")
        );
        assert_eq!(
            lod_field("land_drop_amount").binding.legacy_field,
            Some("fLODLandDropAmount")
        );
        assert_eq!(
            lod_field("terrain_texture_fade_millis")
                .binding
                .legacy_field,
            Some("uTerrainTextureFadeTime")
        );
        assert_eq!(
            lod_field("keep_low_detail_terrain").binding.legacy_field,
            Some("bKeepLowDetailTerrain")
        );
    }
}
