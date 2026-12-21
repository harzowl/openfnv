//! Terrain LOD settings, quadtree, streaming and extraction tests.

mod object_masking;
mod retail;

use std::collections::BTreeMap;

use bevy::asset::AssetApp;
use bevy::mesh::Mesh;
use bevy::render::mesh::VertexAttributeValues;

use super::extract::{LodChunkCache, prepared_lod_node};
use super::material::ATTRIBUTE_MORPH_HEIGHT;
use super::settings::{
    DEFAULT_SPLIT_DISTANCE_MULT, DlodSettings, LOD_NOISE_TEXTURE, MORPH_END_DISTANCE_MULT,
    MORPH_START_DISTANCE_MULT, dlod_settings_path, lod_model_path, lod_worldspace,
};
use super::stream::TerrainLodStream;
use super::tree::{LodNodeKey, LodView};

/// Builds one synthetic `.DLODSettings` payload.
fn settings_bytes(settings: DlodSettings) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(24);

    for value in [settings.min_level, settings.max_level, settings.root_level] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }

    for value in [
        settings.min_x,
        settings.min_y,
        settings.max_x,
        settings.max_y,
    ] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }

    bytes.extend_from_slice(&settings.block_level.to_le_bytes());

    bytes
}

/// Returns WastelandNV's retail DLOD settings values.
pub(super) fn wasteland_settings() -> DlodSettings {
    DlodSettings {
        min_level: 4,
        max_level: 32,
        root_level: 128,
        min_x: -64,
        min_y: -64,
        max_x: 63,
        max_y: 63,
        block_level: 4,
    }
}

/// Returns whether one selected node contains a cell center.
fn node_contains(node: LodNodeKey, cell_x: i32, cell_y: i32) -> bool {
    let min_x = i32::from(node.x);
    let min_y = i32::from(node.y);
    let level = node.level as i32;

    cell_x >= min_x && cell_x < min_x + level && cell_y >= min_y && cell_y < min_y + level
}

#[test]
fn parses_retail_dlod_settings_and_rejects_invalid_files() {
    let settings = wasteland_settings();
    let bytes = settings_bytes(settings);

    assert_eq!(DlodSettings::parse(&bytes), Some(settings));
    assert!(DlodSettings::parse(&bytes[..23]).is_none());

    let mut invalid = settings;
    invalid.min_level = 0;
    assert!(DlodSettings::parse(&settings_bytes(invalid)).is_none());

    let mut invalid = settings;
    invalid.max_level = 2;
    assert!(DlodSettings::parse(&settings_bytes(invalid)).is_none());

    let mut invalid = settings;
    invalid.root_level = 16;
    assert!(DlodSettings::parse(&settings_bytes(invalid)).is_none());

    let mut invalid = settings;
    invalid.root_level = super::settings::MAX_LOD_LEVEL + 1;
    invalid.max_level = invalid.root_level;
    assert!(DlodSettings::parse(&settings_bytes(invalid)).is_none());

    let mut invalid = settings;
    invalid.block_level = super::settings::MAX_LOD_LEVEL + 1;
    assert!(DlodSettings::parse(&settings_bytes(invalid)).is_none());
}

#[test]
fn extreme_selection_inputs_stay_bounded() {
    let settings = DlodSettings {
        min_level: 1,
        max_level: u32::MAX,
        root_level: u32::MAX,
        min_x: i16::MIN,
        min_y: i16::MIN,
        max_x: i16::MAX,
        max_y: i16::MAX,
        block_level: u32::MAX,
    };
    let nodes = settings.select_nodes(goodsprings_view());
    let blocks = settings.select_object_blocks(&openfnv_settings::Lod::default(), 0.0, 0.0);

    assert!(nodes.len() <= 16_384);
    assert!(blocks.len() <= 16_384);
}

#[test]
fn builds_retail_lod_asset_paths() {
    let node = LodNodeKey {
        level: 8,
        x: -8,
        y: -16,
    };

    assert_eq!(
        dlod_settings_path("WastelandNV"),
        "LODSettings\\WastelandNV.DLODSettings"
    );
    assert_eq!(
        lod_model_path("WastelandNV", node),
        "Landscape\\LOD\\WastelandNV\\WastelandNV.Level8.X-8.Y-16.NIF"
    );
}

/// Returns the retail view at the Goodsprings cell centre.
pub(super) fn goodsprings_view() -> LodView {
    LodView {
        x: -71680.0,
        y: 2048.0,
        cell_x: -18,
        cell_y: 0,
        grid_size: 5,
        split_distance_mult: DEFAULT_SPLIT_DISTANCE_MULT,
        morph_start_distance_mult: MORPH_START_DISTANCE_MULT,
        morph_end_distance_mult: MORPH_END_DISTANCE_MULT,
    }
}

#[test]
fn selects_retail_quadtree_leaves_around_goodsprings() {
    let settings = wasteland_settings();
    let nodes = settings.select_nodes(goodsprings_view());

    assert!(nodes.contains(&LodNodeKey {
        level: 4,
        x: -20,
        y: 0,
    }));
    assert!(nodes.iter().all(|node| node.level <= settings.max_level));
    assert!(nodes.iter().all(|node| node.level >= settings.min_level));

    let cell_x = -18;
    let cell_y = 0;
    let leaves: Vec<_> = nodes
        .iter()
        .copied()
        .filter(|node| node_contains(*node, cell_x, cell_y))
        .collect();
    assert_eq!(
        leaves,
        [LodNodeKey {
            level: 4,
            x: -20,
            y: 0,
        }]
    );

    let covered: u32 = nodes.iter().map(|node| node.level * node.level).sum();

    assert_eq!(covered, settings.root_level * settings.root_level);
    assert!(
        nodes
            .iter()
            .filter(|node| node.level == settings.min_level)
            .count()
            > 1
    );
}

/// Asserts the recorded leaf count per quadtree level for the Goodsprings view.
fn assert_recorded_leaf_counts(nodes: &[LodNodeKey]) {
    let mut counts = BTreeMap::new();

    for node in nodes {
        *counts.entry(node.level).or_insert(0usize) += 1;
    }

    assert_eq!(counts.get(&4), Some(&40));
    assert_eq!(counts.get(&8), Some(&30));
    assert_eq!(counts.get(&16), Some(&22));
    assert_eq!(counts.get(&32), Some(&8));
    assert_eq!(nodes.len(), 100);
}

#[test]
fn selection_matches_the_recorded_goodsprings_quadtree() {
    let settings = wasteland_settings();
    let view = LodView {
        x: -72151.5,
        y: 643.0,
        cell_x: -18,
        cell_y: 0,
        grid_size: 5,
        split_distance_mult: 1.5,
        morph_start_distance_mult: MORPH_START_DISTANCE_MULT,
        morph_end_distance_mult: MORPH_END_DISTANCE_MULT,
    };
    let nodes = settings.select_nodes(view);

    assert_recorded_leaf_counts(&nodes);

    let node = LodNodeKey {
        level: 4,
        x: -20,
        y: 4,
    };
    assert!((settings.morph_factor(node, view) - 0.41288).abs() < 2e-4);
    assert_eq!(
        settings.morph_factor(
            LodNodeKey {
                level: 4,
                x: -16,
                y: 0,
            },
            view,
        ),
        1.0
    );
    assert_eq!(
        settings.morph_factor(
            LodNodeKey {
                level: 32,
                x: 0,
                y: 32,
            },
            view,
        ),
        0.0
    );
}

#[test]
fn square_distance_is_compared_as_a_distance_not_a_square() {
    let settings = wasteland_settings();
    let node = LodNodeKey {
        level: 8,
        x: -16,
        y: -8,
    };
    assert_eq!(node.center(), (-49152.0, -16384.0));
    assert!((node.distance(-65636.0, -16384.0) - 100.0).abs() < 0.01);
    assert_eq!(
        node.parent(&settings),
        Some(LodNodeKey {
            level: 16,
            x: -16,
            y: -16,
        })
    );
    assert_eq!(node.children().len(), 4);
}

#[test]
fn high_detail_range_matches_the_recorded_loaded_window() {
    let high_detail = goodsprings_view()
        .high_detail_uniform(openfnv_settings::Lod::default().terrain.land_drop_amount);

    assert_eq!(high_detail.x, -71680.0);
    assert_eq!(high_detail.y, 2048.0);
    assert_eq!(high_detail.z, 10225.0);
    assert_eq!(high_detail.w, 230.0);

    let lowered = goodsprings_view().high_detail_uniform(180.0);
    assert_eq!(lowered.w, 180.0);
}

#[test]
fn object_lod_toggles_control_block_selection() {
    let settings = wasteland_settings();
    let lod = openfnv_settings::Lod::default();
    let spawn = (-73162.9, 1312.4);

    assert!(
        !settings
            .select_object_blocks(&lod, spawn.0, spawn.1)
            .is_empty()
    );
    assert!(
        settings
            .select_object_blocks(
                &openfnv_settings::Lod {
                    terrain: openfnv_settings::LodTerrain {
                        use_distant_object_blocks: false,
                        ..lod.terrain
                    },
                    ..lod
                },
                spawn.0,
                spawn.1,
            )
            .is_empty()
    );
    assert!(
        settings
            .select_object_blocks(
                &openfnv_settings::Lod {
                    terrain: openfnv_settings::LodTerrain {
                        display_lod_buildings: false,
                        ..lod.terrain
                    },
                    ..lod
                },
                spawn.0,
                spawn.1,
            )
            .is_empty()
    );
}

#[test]
fn minimum_level_root_does_not_split() {
    let settings = DlodSettings {
        min_level: 4,
        max_level: 4,
        root_level: 4,
        min_x: 0,
        min_y: 0,
        max_x: 3,
        max_y: 3,
        block_level: 4,
    };
    let view = LodView {
        x: 500.0,
        y: 500.0,
        cell_x: 0,
        cell_y: 0,
        grid_size: 5,
        split_distance_mult: 0.75,
        morph_start_distance_mult: MORPH_START_DISTANCE_MULT,
        morph_end_distance_mult: MORPH_END_DISTANCE_MULT,
    };
    let nodes = settings.select_nodes(view);

    assert_eq!(
        nodes,
        [LodNodeKey {
            level: 4,
            x: 0,
            y: 0,
        }]
    );
}

#[test]
fn child_worldspaces_can_inherit_parent_lod() {
    use openfnv_core::FormId;
    use openfnv_data::{RecordKind, Worldspace};
    use openfnv_world::World;

    let mut world = World::new();
    let parent = world
        .add_form(FormId::from_raw(0x800), RecordKind::Worldspace, 0)
        .expect("parent");
    let child = world
        .add_form(FormId::from_raw(0x801), RecordKind::Worldspace, 0)
        .expect("child");
    let sibling = world
        .add_form(FormId::from_raw(0x802), RecordKind::Worldspace, 0)
        .expect("sibling");
    world
        .set_worldspace(parent, Worldspace::default())
        .expect("parent data");
    world
        .set_worldspace(
            child,
            Worldspace {
                parent: Some(FormId::from_raw(0x800)),
                inheritance: openfnv_data::WorldspaceInheritance {
                    parent_use_flags: 1 << 1,
                    ..Default::default()
                },
                ..Worldspace::default()
            },
        )
        .expect("child data");
    world
        .set_worldspace(
            sibling,
            Worldspace {
                parent: Some(FormId::from_raw(0x800)),
                inheritance: openfnv_data::WorldspaceInheritance {
                    parent_use_flags: 1,
                    ..Default::default()
                },
                ..Worldspace::default()
            },
        )
        .expect("sibling data");

    assert_eq!(lod_worldspace(&world, child), parent);
    assert_eq!(lod_worldspace(&world, sibling), sibling);
}

/// Builds a headless app with the terrain LOD plugins and asset stores.
fn lod_plugin_app() -> bevy::prelude::App {
    use bevy::prelude::App;

    let mut app = App::new();

    app.add_plugins(bevy::asset::AssetPlugin::default())
        .init_asset::<bevy::shader::Shader>()
        .insert_resource(bevy::prelude::Time::<()>::default())
        .insert_resource(bevy::asset::Assets::<bevy::mesh::Mesh>::default())
        .insert_resource(bevy::asset::Assets::<crate::material::world::WorldMaterial>::default())
        .insert_resource(bevy::asset::Assets::<super::material::TerrainLodMaterial>::default())
        .insert_resource(bevy::asset::Assets::<bevy::image::Image>::default())
        .insert_resource(crate::settings::RenderSettings::default())
        .init_resource::<crate::render::SkyLookFrame>()
        .add_plugins(super::TerrainLodPlugin);

    app
}

#[test]
fn plugin_update_runs_without_a_session() {
    let mut app = lod_plugin_app();

    app.update();
}

#[test]
fn empty_stream_has_no_visible_nodes() {
    let stream = TerrainLodStream::default();
    assert!(stream.visible_nodes().is_empty());
    assert_eq!(stream.spawned_nodes().count(), 0);
}
