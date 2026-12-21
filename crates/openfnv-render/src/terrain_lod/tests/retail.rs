//! Retail terrain LOD extraction and worker tests.

use bevy::prelude::App;
use openfnv_core::FormId;
use openfnv_game::Session;

use super::*;

use crate::{GameAssets, SessionHost};

use crate::terrain_lod::objects::{
    CellCoordinate, ObjectBlockCache, ObjectBlockDetail, ObjectBlockKey, ObjectBlockRequest,
    prepared_object_block,
};
use crate::terrain_lod::settings::object_block_model_path;
use crate::terrain_lod::stream::ObjectLodStream;

/// Loads Goodsprings and its retail WastelandNV terrain LOD settings.
fn goodsprings_lod() -> Option<(
    openfnv_world::World,
    openfnv_assets::AssetSource,
    openfnv_core::FormId,
    String,
    DlodSettings,
)> {
    let (world, assets, cell) = crate::tests::retail::goodsprings_world()?;
    let worldspace = world.cell(cell).and_then(openfnv_world::Cell::worldspace)?;
    let root = lod_worldspace(&world, worldspace);
    let root_id = world.form_data(root)?.id();
    let name = world.worldspace_data(root)?.named.editor_id.clone()?;
    let settings = DlodSettings::load(&assets, &name)?;

    Some((world, assets, root_id, name, settings))
}

/// Opens a headless terrain LOD app at the Goodsprings spawn pose.
fn goodsprings_app() -> Option<(App, FormId)> {
    goodsprings_app_with_scene(false)
}

/// Opens a headless terrain LOD app with or without an empty scene stream resource.
pub(super) fn goodsprings_app_with_scene(init_scene: bool) -> Option<(App, FormId)> {
    let (world, assets, root_id, _name, _settings) = goodsprings_lod()?;
    let session = Session::builder()
        .world(world)
        .cell_id(FormId::from_raw(0x000d_aebb))
        .cell_radius(2)
        .build()
        .expect("session");
    let mut app = super::lod_plugin_app();

    if init_scene {
        app.init_resource::<crate::scene::stream::SceneStream>();
    }

    app.insert_resource(SessionHost::new(session))
        .insert_resource(GameAssets::new(assets));
    app.update();

    Some((app, root_id))
}

/// Advances an app until `ready` succeeds or the timeout expires.
fn wait_for_app(app: &mut App, mut ready: impl FnMut(&App) -> bool, label: &str) {
    use std::time::{Duration, Instant};

    let deadline = Instant::now() + Duration::from_secs(30);

    loop {
        app.update();

        if ready(app) {
            return;
        }

        assert!(Instant::now() < deadline, "{label} timed out");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Asserts one LOD mesh's morph heights and world positions match the retail chunk.
fn assert_lod_mesh_heights(mesh: &Mesh) {
    let Some(VertexAttributeValues::Float32(morphs)) = mesh.attribute(ATTRIBUTE_MORPH_HEIGHT)
    else {
        panic!("lod mesh has no morph heights");
    };
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("lod mesh has no positions");
    };
    assert_eq!(morphs.len(), positions.len());
    assert!(
        morphs
            .iter()
            .zip(positions)
            .all(|(morph, position)| (morph - position[1]).abs() < 0.01)
    );
    assert!(
        positions
            .iter()
            .any(|position| (position[0] + 81920.0).abs() < 160.0)
    );
}

#[test]
fn loads_retail_lod_settings_and_extracts_a_lod_mesh_and_textures() {
    let Some((_world, assets, root_id, name, settings)) = goodsprings_lod() else {
        return;
    };

    assert_eq!(name, "WastelandNV");
    assert_eq!(settings, wasteland_settings());

    let node = LodNodeKey {
        level: 4,
        x: -20,
        y: 0,
    };
    let mut cache = LodChunkCache::default();
    let chunk = prepared_lod_node(&assets, &mut cache, root_id, &name, node);

    assert!(!chunk.is_empty());
    assert!(chunk.diffuse.is_some());
    assert!(chunk.normal.is_some());

    let mesh = chunk.mesh.as_ref().expect("lod mesh");
    assert!(matches!(
        mesh.attribute(Mesh::ATTRIBUTE_POSITION),
        Some(VertexAttributeValues::Float32x3(_))
    ));
    assert!(matches!(
        mesh.attribute(Mesh::ATTRIBUTE_UV_0),
        Some(VertexAttributeValues::Float32x2(_))
    ));
    assert_lod_mesh_heights(mesh);
    assert!(settings.select_nodes(goodsprings_view()).contains(&node));
}

#[test]
fn loads_the_shared_retail_lod_noise_map_when_available() {
    let Some((_world, assets, _root_id, _name, _settings)) = goodsprings_lod() else {
        return;
    };
    let bytes = assets
        .read_archive_path(LOD_NOISE_TEXTURE)
        .expect("terrain lod noise texture");
    let dds = openfnv_formats_dds::Dds::from_shared_bytes(bytes).expect("noise dds");

    assert_eq!(dds.width(), 512);
    assert_eq!(dds.height(), 512);
}

/// Waits for the terrain LOD worker to return one completed window.
fn poll_lod_window(
    service: &mut crate::terrain_lod::TerrainLodService,
) -> crate::terrain_lod::TerrainLodWindow {
    use std::time::{Duration, Instant};

    let deadline = Instant::now() + Duration::from_secs(30);

    loop {
        if let Some(response) = service.poll() {
            return response.result.expect("lod window");
        }

        assert!(Instant::now() < deadline, "terrain lod worker timed out");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn worker_prepares_selected_lod_chunks_when_available() {
    use std::sync::{Arc, RwLock};

    let Some((world, assets, root_id, name, settings)) = goodsprings_lod() else {
        return;
    };
    let nodes = settings.select_nodes(goodsprings_view());
    let expected_chunks = nodes.len();
    let request = crate::terrain_lod::TerrainLodRequest {
        worldspace: Some(root_id),
        worldspace_name: name,
        nodes,
        blocks: Vec::new(),
    };
    let handles = crate::scene::worker::SessionHandles {
        world: Arc::new(RwLock::new(world)),
        assets: Arc::new(assets),
        models: Arc::new(openfnv_models::ModelCache::default()),
    };
    let mut service = crate::terrain_lod::TerrainLodService::builder()
        .handles(handles)
        .build()
        .expect("service");

    service.request(request);

    let window = poll_lod_window(&mut service);

    assert_eq!(window.chunks.len(), expected_chunks);
    assert!(window.blocks.is_empty());
    assert!(window.chunks.len() > 10);
    assert!(window.chunks.iter().all(|chunk| !chunk.is_empty()));
    assert!(
        window
            .chunks
            .iter()
            .all(|chunk| chunk.diffuse.is_some() && chunk.normal.is_some())
    );
}

/// Advances the headless app until every requested LOD node is visible.
fn wait_for_lod_stream(app: &mut App, expected: usize) {
    wait_for_app(
        app,
        |app| {
            app.world()
                .resource::<TerrainLodStream>()
                .visible_nodes()
                .len()
                == expected
        },
        "headless terrain lod",
    );
}

/// Asserts one visible terrain LOD window's assets, uniforms and entities.
fn assert_lod_stream(app: &mut App, expected: usize) {
    use bevy::prelude::{Assets, Image, Mesh3d, MeshMaterial3d, Visibility};

    use crate::terrain_lod::material::TerrainLodMaterial;

    let visible = app
        .world()
        .resource::<TerrainLodStream>()
        .visible_nodes()
        .len();
    let meshes = app.world().resource::<Assets<Mesh>>().len();
    let materials = app.world().resource::<Assets<TerrainLodMaterial>>();
    let images = app.world().resource::<Assets<Image>>().len();

    assert_eq!(visible, expected);
    assert!(meshes >= expected, "terrain meshes were not spawned");
    assert_eq!(materials.len(), expected);
    assert!(images >= expected * 2, "headless textures were not spawned");

    for (_, material) in materials.iter() {
        let uniform = material.uniform();

        assert_eq!(uniform.high_detail.w, 230.0);
        assert_eq!(uniform.high_detail.z, 10225.0);
        assert!((0.0..=1.0).contains(&uniform.chunk.x));
        assert_eq!(uniform.chunk.w, 1.0);
    }

    let mut query = app
        .world_mut()
        .query::<(&Mesh3d, &MeshMaterial3d<TerrainLodMaterial>, &Visibility)>();
    let visible_entities = query
        .iter(app.world())
        .filter(|(_, _, visibility)| **visibility == Visibility::Visible)
        .count();

    assert_eq!(visible_entities, expected);
}

#[test]
fn plugin_streams_retail_lod_chunks_headlessly() {
    let Some((mut app, _root_id)) = goodsprings_app() else {
        return;
    };

    let expected = app
        .world()
        .resource::<crate::terrain_lod::TerrainLodViewState>()
        .nodes
        .len();

    assert!(expected > 10, "expected a populated LOD view");
    wait_for_lod_stream(&mut app, expected);
    assert_lod_stream(&mut app, expected);
}

#[test]
fn builds_retail_object_block_paths() {
    let node = LodNodeKey {
        level: 4,
        x: -8,
        y: 24,
    };

    assert_eq!(
        object_block_model_path("WastelandNV", node, false),
        "Landscape\\LOD\\WastelandNV\\blocks\\WastelandNV.Level4.X-8.Y24.NIF"
    );
    assert_eq!(
        object_block_model_path("WastelandNV", node, true),
        "Landscape\\LOD\\WastelandNV\\blocks\\WastelandNV.Level4.high.X-8.Y24.NIF"
    );
}

#[test]
fn selects_retail_object_blocks_around_goodsprings() {
    let Some((_world, _assets, _root_id, _name, settings)) = goodsprings_lod() else {
        return;
    };
    let lod = openfnv_settings::Lod::default();
    let spawn = (-73162.9, 1312.4);
    let blocks = settings.select_object_blocks(&lod, spawn.0, spawn.1);
    let tower = ObjectBlockRequest {
        node: LodNodeKey {
            level: 4,
            x: -16,
            y: 0,
        },
        detail: ObjectBlockDetail::new(false),
    };

    assert!(blocks.contains(&tower));
    assert!(blocks.iter().all(|block| block.node.level == 4));
    assert!(blocks.iter().any(|block| block.detail.is_high()));
    assert!(blocks.iter().all(|block| {
        let distance = block.node.distance(spawn.0, spawn.1);
        distance < lod.distances.block_load_distance
            && block.detail.is_high() == (distance >= lod.distances.block_load_distance_low)
    }));
}

#[test]
fn extracts_the_retail_goodsprings_water_tower_from_its_object_block() {
    use bevy::render::mesh::VertexAttributeValues;

    let Some((_world, assets, root_id, name, _settings)) = goodsprings_lod() else {
        return;
    };
    let request = ObjectBlockRequest {
        node: LodNodeKey {
            level: 4,
            x: -16,
            y: 0,
        },
        detail: ObjectBlockDetail::new(false),
    };
    let mut cache = ObjectBlockCache::default();
    let block = prepared_object_block(&assets, &mut cache, root_id, &name, request);

    assert!(!block.is_empty());
    assert_eq!(block.materials.len(), 1);
    assert!(block.materials[0].image.is_some());
    assert_eq!(block.segments.len(), 16);

    let tower = block
        .segments
        .iter()
        .find(|segment| segment.cell == Some(CellCoordinate::new(-16, 3)))
        .expect("tower segment");
    let Some(VertexAttributeValues::Float32x3(positions)) =
        tower.mesh.attribute(bevy::mesh::Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("tower segment has no positions");
    };
    let top = positions
        .iter()
        .map(|position| position[1])
        .fold(f32::MIN, f32::max);
    let near_tower = positions.iter().any(|position| {
        (position[0] + 61936.0).abs() < 700.0
            && (position[2] + 14752.0).abs() < 700.0
            && position[1] > 11800.0
    });

    assert!((top - 11993.7).abs() < 1.0, "tower top {top}");
    assert!(near_tower, "tower segment has no tower geometry");
}

/// Returns the key of the level-4 block holding the Goodsprings water tower.
pub(super) fn tower_block_key(root_id: FormId) -> ObjectBlockKey {
    ObjectBlockKey {
        worldspace: root_id,
        node: LodNodeKey {
            level: 4,
            x: -16,
            y: 0,
        },
        detail: ObjectBlockDetail::new(false),
    }
}

/// Waits until the tower block is spawned and its tower segment is visible.
pub(super) fn wait_for_tower_block(app: &mut App, key: ObjectBlockKey) {
    wait_for_app(
        app,
        |app| {
            let stream = app.world().resource::<ObjectLodStream>();

            stream.block_segments(key).is_some_and(|segments| {
                assert_eq!(segments.len(), 16);

                let tower = segments
                    .iter()
                    .find(|segment| segment.cell == Some(CellCoordinate::new(-16, 3)))
                    .copied()
                    .expect("tower segment");

                assert!(stream.spawned_blocks().contains(&key));
                assert!(stream.block_material(key).is_some());
                assert!(stream.segment_count() >= 16);

                tower.visible
            })
        },
        "object block stream",
    );
}

#[test]
fn plugin_streams_retail_object_blocks_headlessly() {
    use bevy::prelude::{MeshMaterial3d, Visibility};

    let Some((mut app, root_id)) = goodsprings_app() else {
        return;
    };
    let key = tower_block_key(root_id);
    wait_for_tower_block(&mut app, key);

    use crate::material::world::WorldMaterial;

    let mut query = app
        .world_mut()
        .query_filtered::<&Visibility, bevy::prelude::With<MeshMaterial3d<WorldMaterial>>>();
    let visible = query
        .iter(app.world())
        .filter(|visibility| **visibility == Visibility::Visible)
        .count();

    assert!(visible > 0, "object block segments were not shown");
}
