//! Background-style generation of terrain LOD cache blocks.

use std::collections::{HashMap, HashSet, VecDeque};
use std::time::{Duration, Instant};

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_engine::DEFAULT_LAND_TEXTURE;
use openfnv_formats::FormId;
use openfnv_formats::esm::{Record, Worldspace};
use openfnv_formats::terrain::Terrain;

use crate::cell::target::CellCoord;

use super::super::cell::{CellRecordCache, DEFAULT_LAND_HEIGHT};
use super::super::query;
use super::super::stream::CellRingState;
use super::super::{CellInput, LandscapeTextures, LoadSources, lod_stream};
use super::generate::BlockInput;
use super::{TerrainBlock, TerrainLodCache, TerrainLodReady, generate_and_store};
use crate::Player;

/// Main-thread time allowed for generating one frame's cache blocks.
const GENERATE_BUDGET: Duration = Duration::from_millis(4);

/// Pending terrain LOD generation state.
#[derive(Resource, Default)]
pub(crate) struct TerrainLodGeneration {
    /// Player cell used to build the last queue.
    center: Option<CellCoord>,

    /// Worldspace used to build the last queue.
    world: Option<String>,

    /// Blocks needed before the loading screen can close.
    initial: Vec<TerrainBlock>,

    /// Blocks still to generate.
    queue: VecDeque<TerrainBlock>,
}

/// System parameters used by terrain LOD cache generation.
#[derive(SystemParam)]
pub(crate) struct TerrainLodPrefetch<'w, 's> {
    /// Cell loader input.
    input: CellInput<'w>,

    /// Parsed cell records.
    records: ResMut<'w, CellRecordCache>,

    /// Resolved landscape textures.
    textures: ResMut<'w, LandscapeTextures>,

    /// Generated terrain cache.
    cache: ResMut<'w, TerrainLodCache>,

    /// Cell ring state.
    state: ResMut<'w, CellRingState>,

    /// Pending generation state.
    generation: ResMut<'w, TerrainLodGeneration>,

    /// Loading-screen readiness.
    lod_ready: ResMut<'w, TerrainLodReady>,

    /// Player query.
    players: Query<'w, 's, &'static Player>,
}

/// Generates terrain LOD cache blocks around the player.
pub(crate) fn prefetch_terrain_lod(mut prefetch: TerrainLodPrefetch) {
    let Ok(player) = prefetch.players.single() else {
        prefetch.lod_ready.ready = true;

        return;
    };
    let center = CellCoord::from_world(player.position);
    let Some((sources, worldspace, _)) = lod_stream::sources_for(&prefetch.input) else {
        prefetch.lod_ready.ready = true;

        return;
    };
    let Some(world) = worldspace
        .as_ref()
        .and_then(|world| world.editor_id.as_deref())
        .map(str::to_ascii_lowercase)
    else {
        prefetch.lod_ready.ready = true;

        return;
    };

    if prefetch.generation.center != Some(center)
        || prefetch.generation.world.as_deref() != Some(&world)
    {
        rebuild_queue(
            &mut prefetch.generation,
            &prefetch.cache,
            sources.source,
            &world,
            center,
            &mut prefetch.lod_ready,
        );
    }

    let index = prefetch.state.cells.clone();
    let mut batch = GenerateBatch {
        sources: &sources,
        worldspace: worldspace.as_ref(),
        index: index.as_deref(),
        records: &mut prefetch.records,
        textures: &mut prefetch.textures,
        cache: &mut prefetch.cache,
    };
    generate_batch(&mut prefetch.generation, &mut batch, &mut prefetch.state);

    if !prefetch.lod_ready.ready && initial_cached(&prefetch.generation, &prefetch.cache) {
        prefetch.lod_ready.ready = true;
    }
}

/// Inputs for one generation frame.
struct GenerateBatch<'a, 'w> {
    /// Cell loader sources.
    sources: &'a LoadSources<'w>,

    /// Target worldspace.
    worldspace: Option<&'a Worldspace>,

    /// Cell grid index.
    index: Option<&'a query::CellIndex>,

    /// Parsed cell records.
    records: &'a mut CellRecordCache,

    /// Resolved landscape textures.
    textures: &'a mut LandscapeTextures,

    /// Generated terrain cache.
    cache: &'a mut TerrainLodCache,
}

/// Generates queued blocks until the frame budget is spent.
fn generate_batch(
    generation: &mut TerrainLodGeneration,
    batch: &mut GenerateBatch<'_, '_>,
    state: &mut CellRingState,
) {
    let started = Instant::now();

    while started.elapsed() < GENERATE_BUDGET {
        let Some(block) = generation.queue.pop_front() else {
            break;
        };

        if batch.cache.has_block(&block) {
            continue;
        }

        let generated = generate_block(
            batch.sources,
            batch.worldspace,
            batch.index,
            batch.records,
            batch.textures,
            batch.cache,
            &block,
        );

        if generated {
            state.drawn_revision += 1;
        } else {
            generation.initial.retain(|initial| initial != &block);
        }
    }
}

/// Rebuilds the generation queue for a new player cell or worldspace.
fn rebuild_queue(
    generation: &mut TerrainLodGeneration,
    cache: &TerrainLodCache,
    source: &openfnv_formats::asset::AssetSource,
    world: &str,
    center: CellCoord,
    lod_ready: &mut TerrainLodReady,
) {
    generation.center = Some(center);
    generation.world = Some(world.to_string());
    generation.initial = initial_blocks(source, world, center);
    generation.queue.clear();

    let TerrainLodGeneration { initial, queue, .. } = generation;
    fill_queue(cache, source, world, center, initial, queue);
    lod_ready.ready = initial_cached(generation, cache);
}

/// Returns whether every block needed for the loading screen is cached.
fn initial_cached(generation: &TerrainLodGeneration, cache: &TerrainLodCache) -> bool {
    generation
        .initial
        .iter()
        .all(|block| cache.has_block(block))
}

/// Builds the level-4 blocks needed for the first loaded view.
fn initial_blocks(
    source: &openfnv_formats::asset::AssetSource,
    world: &str,
    center: CellCoord,
) -> Vec<TerrainBlock> {
    let Some(base) = super::super::lod::level4_base(source, world, center) else {
        return Vec::new();
    };
    let mut blocks = Vec::with_capacity(9);

    for offset_y in -1..=1 {
        for offset_x in -1..=1 {
            blocks.push(TerrainBlock {
                world: world.to_string(),
                level: 4,
                base: (base.0 + offset_x * 4, base.1 + offset_y * 4),
            });
        }
    }

    blocks
}

/// Queues the initial and visible blocks that are not cached yet.
fn fill_queue(
    cache: &TerrainLodCache,
    source: &openfnv_formats::asset::AssetSource,
    world: &str,
    center: CellCoord,
    initial: &[TerrainBlock],
    queue: &mut VecDeque<TerrainBlock>,
) {
    let mut seen = HashSet::new();

    for block in initial
        .iter()
        .cloned()
        .chain(super::super::lod::visible_blocks(source, world, center))
    {
        if cache.has_block(&block) || !seen.insert((block.level, block.base)) {
            continue;
        }

        queue.push_back(block);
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
    let mut collector = TerrainCollector {
        cell_records: records,
        landscape_textures: textures,
        lod_cache: cache,
        colors: HashMap::new(),
        texture: None,
    };

    for cell_y in 0..4 {
        for cell_x in 0..4 {
            let coord = CellCoord::new(block.base.0 + cell_x, block.base.1 + cell_y);
            cells.push(collector.find(sources, index, coord));
        }
    }

    let TerrainCollector {
        lod_cache: cache,
        colors,
        texture,
        ..
    } = collector;
    let default_height = worldspace
        .and_then(|worldspace| worldspace.default_land_height)
        .unwrap_or(DEFAULT_LAND_HEIGHT);
    let texture = texture.or_else(|| Some(DEFAULT_LAND_TEXTURE.to_string()));
    let base_average = texture
        .as_deref()
        .and_then(|path| cache.average_color(path, sources.source))
        .unwrap_or([1.0; 3]);

    let input = BlockInput {
        level: block.level,
        cells: &cells,
        colors: &colors,
        default_height,
        texture,
        base_average,
    };

    generate_and_store(cache, block, &input)
}

/// Collects cells and layer colours for one block.
struct TerrainCollector<'a> {
    /// Parsed cell records.
    cell_records: &'a mut CellRecordCache,

    /// Resolved landscape textures.
    landscape_textures: &'a mut LandscapeTextures,

    /// Generated terrain cache.
    lod_cache: &'a mut TerrainLodCache,

    /// Linear mean colour for each layer.
    colors: HashMap<FormId, [f32; 3]>,

    /// First base texture found in the block.
    texture: Option<String>,
}

impl TerrainCollector<'_> {
    /// Loads one cell's terrain and records its layers.
    fn find(
        &mut self,
        sources: &LoadSources<'_>,
        index: Option<&query::CellIndex>,
        coord: CellCoord,
    ) -> Option<Terrain> {
        let cell = index?.find(coord)?;
        let cell_records = self.cell_records.records(sources.plugin, cell.form_id);
        let form = query::find_landscape_form(&cell_records)?;
        let landscape = match sources.plugin.record(form).ok().flatten()? {
            Record::Landscape { landscape } => landscape,
            _ => return None,
        };

        terrain_textures(sources, &landscape, self.landscape_textures);

        let terrain = Terrain::from_landscape(&landscape).ok()?;

        for quadrant in &terrain.quadrants {
            for layer in quadrant
                .base_texture
                .iter()
                .chain(quadrant.alpha_layers.iter().map(|layer| &layer.texture))
            {
                let Some(path) = self
                    .landscape_textures
                    .path(layer.texture)
                    .map(str::to_string)
                else {
                    continue;
                };

                if let Some(color) = self.lod_cache.average_color(&path, sources.source) {
                    self.colors.insert(layer.texture, color);
                }
            }
        }

        if self.texture.is_none() {
            self.texture = terrain
                .quadrants
                .iter()
                .find_map(|quadrant| quadrant.base_texture.as_ref())
                .and_then(|layer| self.landscape_textures.path(layer.texture))
                .map(str::to_string);
        }

        Some(terrain)
    }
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
