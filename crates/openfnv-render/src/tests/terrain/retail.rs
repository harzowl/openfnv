//! Retail terrain blending tests.

use super::super::retail::{goodsprings_scene, goodsprings_world};
use openfnv_core::FormId;
use openfnv_models::ModelCache;

use crate::scene::chunk_snapshot::ChunkSnapshot;
use crate::terrain::DEFAULT_LAND_TEXTURE_PATH;
use crate::{TerrainSurface, WorldScene};

/// Asserts every terrain surface layer resolved to a real image index.
fn assert_terrain_layers_resolved(scene: &WorldScene) {
    assert!(scene.terrain > 0, "cell has no terrain");

    for mesh in scene.meshes.iter().take(scene.terrain) {
        let surface = mesh.terrain.as_ref().expect("terrain surface");

        assert!(
            surface.layers.iter().all(Option::is_some),
            "unresolved terrain layer: {:?}",
            surface.layers
        );
    }
}

/// Maps each terrain cell chunk FormID to its terrain digest.
fn chunk_cell_keys(
    window: Vec<crate::scene::chunk_snapshot::ChunkSnapshot>,
) -> std::collections::BTreeMap<u32, u64> {
    window
        .into_iter()
        .filter_map(|snapshot| match snapshot.key {
            crate::scene::chunk::ChunkKey::Cell { cell, terrain } => {
                Some((cell.raw(), terrain.value()))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn goodsprings_terrain_blends_layers_when_available() {
    let Some((world, assets, _cell)) = goodsprings_world() else {
        return;
    };
    let scene = goodsprings_scene(&world, &assets);
    let mut layered = 0;
    let mut fractional = false;

    for mesh in scene.meshes.iter().take(scene.terrain) {
        let surface = mesh.terrain.as_ref().expect("terrain surface");
        let layer_count = surface.layers.len();

        assert!((1..=16).contains(&layer_count), "{layer_count}");
        assert_eq!(surface.weights.len(), mesh.vertices.len() * layer_count);

        for texture in surface.layers.iter().flatten() {
            assert!(*texture < scene.textures.len());
        }

        if layer_count > 1 {
            layered += 1;
        }

        fractional |= assert_surface_weights(surface, mesh.vertices.len(), layer_count);
    }

    assert!(
        layered > 0,
        "no Goodsprings terrain quadrant blended layers"
    );
    assert!(
        fractional,
        "Goodsprings terrain weights have no transitions"
    );
}

/// Checks one terrain surface's weight rows and reports whether any blend exists.
fn assert_surface_weights(
    surface: &TerrainSurface,
    vertex_count: usize,
    layer_count: usize,
) -> bool {
    let mut fractional = false;

    for vertex in 0..vertex_count {
        let start = vertex * layer_count;
        let weights = &surface.weights[start..start + layer_count];
        let sum: f32 = weights.iter().sum();

        assert!((sum - 1.0).abs() < 1.0e-4, "{sum}");
        fractional |= weights
            .iter()
            .any(|weight| *weight > 0.01 && *weight < 0.99);
    }

    fractional
}

#[test]
fn zero_alpha_texture_resolves_to_the_default_land_texture_when_available() {
    let Some((world, assets, _cell)) = goodsprings_world() else {
        return;
    };
    let cell = FormId::from_raw(0x000d_ae98);
    let Some(scene) = WorldScene::builder()
        .world(&world)
        .cell(cell)
        .assets(&assets)
        .models(&ModelCache::default())
        .radius(0)
        .build()
    else {
        return;
    };

    assert_terrain_layers_resolved(&scene);

    assert!(
        !scene
            .missing_textures
            .keys()
            .any(|path| path.eq_ignore_ascii_case(DEFAULT_LAND_TEXTURE_PATH)),
        "{:?}",
        scene.missing_textures
    );
}

/// Asserts two adjacent chunk snapshots keep identical digests for shared cells.
fn assert_unchanged_chunk_digests(
    before: &std::collections::BTreeMap<u32, u64>,
    after: &std::collections::BTreeMap<u32, u64>,
) {
    let changed: Vec<_> = before
        .iter()
        .filter(|(cell, terrain)| after.get(cell).is_some_and(|other| other != *terrain))
        .map(|(cell, _)| *cell)
        .collect();

    assert!(
        changed.is_empty(),
        "changed overlapping chunks: {changed:?}"
    );
}

#[test]
fn adjacent_lazy_windows_keep_overlapping_chunk_digests_when_available() {
    let Some(path) = openfnv_test_support::game_data_file("FalloutNV.esm") else {
        return;
    };
    let library = openfnv_formats_esm::PluginLibrary::open([path]).expect("library");
    let mut world = openfnv_world::World::new();
    let mut cells = openfnv_loader::DeferredLoad::builder()
        .library(library)
        .world(&mut world)
        .build()
        .expect("deferred")
        .cells;
    let start = FormId::from_raw(0x000d_aebb);
    let handle = world.cell_by_id(start).expect("cell");
    let space = world
        .cell(handle)
        .and_then(openfnv_world::Cell::worldspace)
        .expect("space");
    let grid = world
        .cell(handle)
        .and_then(openfnv_world::Cell::grid)
        .expect("grid");

    cells.ensure_window(&mut world, handle, 2).expect("window");

    let before = chunk_cell_keys(ChunkSnapshot::window(&world, start, 2).expect("before"));

    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let next = world
            .cell_in_grid(space, grid.x + dx, grid.y + dy)
            .expect("neighbor");
        let next_id = world
            .form_data(world.cell(next).expect("next").form())
            .expect("form")
            .id();
        cells.ensure_window(&mut world, next, 2).expect("window");

        let after = chunk_cell_keys(ChunkSnapshot::window(&world, next_id, 2).expect("after"));
        assert_unchanged_chunk_digests(&before, &after);
    }
}

#[test]
fn quadrants_without_base_layers_resolve_the_default_land_texture() {
    let Some((world, assets, _cell)) = goodsprings_world() else {
        return;
    };
    let cell = FormId::from_raw(0x000d_ac57);
    let scene = WorldScene::builder()
        .world(&world)
        .cell(cell)
        .assets(&assets)
        .models(&ModelCache::default())
        .radius(2)
        .build()
        .expect("scene");

    assert!(scene.terrain >= 4, "cell has no terrain");
    assert_terrain_layers_resolved(&scene);
    assert!(
        scene.missing_textures.is_empty(),
        "{:?}",
        scene.missing_textures
    );
}
