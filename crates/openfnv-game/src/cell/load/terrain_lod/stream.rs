//! Background-style generation of terrain LOD cache blocks.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use bevy::prelude::*;
use openfnv_engine::DEFAULT_LAND_TEXTURE;
use openfnv_formats::esm::{Record, Worldspace};
use openfnv_formats::terrain::Terrain;

use crate::cell::target::CellCoord;

use super::super::cell::{CellRecordCache, DEFAULT_LAND_HEIGHT};
use super::super::query;
use super::super::stream::CellRingState;
use super::super::{CellInput, LandscapeTextures, LoadSources, lod_stream};
use super::{TerrainBlock, TerrainLodCache, generate_and_store};
use crate::Player;

/// Main-thread time allowed for generating one frame's cache blocks.
const GENERATE_BUDGET: Duration = Duration::from_millis(4);

/// Blocks per side around the player's block.
const BLOCK_RADIUS: i32 = 1;

/// Pending terrain LOD generation state.
#[derive(Resource, Default)]
pub(crate) struct TerrainLodGeneration {
    /// Player cell used to build the last queue.
    center: Option<CellCoord>,

    /// Worldspace used to build the last queue.
    world: Option<String>,

    /// Blocks still to generate.
    queue: VecDeque<TerrainBlock>,
}

/// Generates level-4 terrain LOD cache blocks around the player.
pub(crate) fn prefetch_terrain_lod(
    input: CellInput,
    mut records: ResMut<CellRecordCache>,
    mut textures: ResMut<LandscapeTextures>,
    mut cache: ResMut<TerrainLodCache>,
    mut state: ResMut<CellRingState>,
    mut generation: ResMut<TerrainLodGeneration>,
    players: Query<&Player>,
) {
    let Ok(player) = players.single() else {
        return;
    };
    let center = CellCoord::from_world(player.position);
    let Some((sources, worldspace, _)) = lod_stream::sources_for(&input) else {
        return;
    };
    let Some(world) = worldspace
        .as_ref()
        .and_then(|world| world.editor_id.as_deref())
        .map(str::to_ascii_lowercase)
    else {
        return;
    };

    if generation.center != Some(center) || generation.world.as_deref() != Some(&world) {
        let Some(base) = super::super::lod::level4_base(sources.source, &world, center) else {
            return;
        };
        generation.center = Some(center);
        generation.world = Some(world.clone());
        generation.queue.clear();
        queue_blocks(&cache, base, &world, &mut generation.queue);
    }

    let index = state.cells.clone();
    let started = Instant::now();

    while started.elapsed() < GENERATE_BUDGET {
        let Some(block) = generation.queue.pop_front() else {
            break;
        };

        if cache.has_block(&block) {
            continue;
        }

        if generate_block(
            &sources,
            worldspace.as_ref(),
            index.as_deref(),
            &mut records,
            &mut textures,
            &mut cache,
            &block,
        ) {
            state.drawn_revision += 1;
        }
    }
}

/// Queues the blocks around the player's level-4 block.
fn queue_blocks(
    cache: &TerrainLodCache,
    base: (i32, i32),
    world: &str,
    queue: &mut VecDeque<TerrainBlock>,
) {
    for offset_y in -BLOCK_RADIUS..=BLOCK_RADIUS {
        for offset_x in -BLOCK_RADIUS..=BLOCK_RADIUS {
            let block = TerrainBlock {
                world: world.to_string(),
                level: 4,
                base: (base.0 + offset_x * 4, base.1 + offset_y * 4),
            };

            if !cache.has_block(&block) {
                queue.push_back(block);
            }
        }
    }
}

/// Generates one block and stores it in the cache.
fn generate_block(
    sources: &LoadSources<'_>,
    worldspace: Option<&Worldspace>,
    index: Option<&query::CellIndex>,
    records: &mut CellRecordCache,
    textures: &mut LandscapeTextures,
    cache: &mut TerrainLodCache,
    block: &TerrainBlock,
) -> bool {
    let mut cells = Vec::with_capacity(16);
    let mut texture = None;

    for cell_y in 0..4 {
        for cell_x in 0..4 {
            let coord = CellCoord::new(block.base.0 + cell_x, block.base.1 + cell_y);
            let terrain = find_terrain(sources, index, records, textures, coord, &mut texture);
            cells.push(terrain);
        }
    }

    let default_height = worldspace
        .and_then(|worldspace| worldspace.default_land_height)
        .unwrap_or(DEFAULT_LAND_HEIGHT);

    generate_and_store(
        cache,
        block,
        &cells,
        default_height,
        texture.or_else(|| Some(DEFAULT_LAND_TEXTURE.to_string())),
    )
}

/// Loads one cell's terrain and records its base texture.
fn find_terrain(
    sources: &LoadSources<'_>,
    index: Option<&query::CellIndex>,
    records: &mut CellRecordCache,
    textures: &mut LandscapeTextures,
    coord: CellCoord,
    texture: &mut Option<String>,
) -> Option<Terrain> {
    let cell = index?.find(coord)?;
    let cell_records = records.records(sources.plugin, cell.form_id);
    let form = query::find_landscape_form(&cell_records)?;
    let landscape = match sources.plugin.record(form).ok().flatten()? {
        Record::Landscape { landscape } => landscape,
        _ => return None,
    };

    terrain_textures(sources, &landscape, textures);

    let terrain = Terrain::from_landscape(&landscape).ok()?;

    if texture.is_none() {
        *texture = terrain
            .quadrants
            .iter()
            .find_map(|quadrant| quadrant.base_texture.as_ref())
            .and_then(|layer| textures.path(layer.texture))
            .map(str::to_string);
    }

    Some(terrain)
}

/// Resolves one landscape's texture layers into the shared table.
fn terrain_textures(
    sources: &LoadSources<'_>,
    landscape: &openfnv_formats::esm::Landscape,
    textures: &mut LandscapeTextures,
) {
    super::super::terrain::load_landscape_textures(
        sources.plugin,
        sources.order,
        landscape,
        textures,
    );
}
