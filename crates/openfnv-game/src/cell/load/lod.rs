//! Distance-terrain and object LOD blocks for the target worldspace.

mod request;
mod surface;
mod terrain;
mod types;

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use bevy::prelude::*;
use openfnv_formats::asset::{AssetPath, AssetSource};
use openfnv_formats::esm::Worldspace;
use openfnv_formats::terrain::DlodSettings;
use tracing::{info, warn};

use self::types::{Block, BlockSets, ChunkMask, square_distance2};
pub(super) use self::types::{DrawnCells, Filter, LodChunk, LodKind, LodTerrain};
pub(super) use self::types::{LodFade, LodFadeState};
use super::super::query::LocatedCell;
use super::super::target::{CellCoord, CellSpace};
use super::LoadWorld;
use super::prefetch::ModelPrefetch;
use super::ring::ring_distance;
use super::terrain_lod::{TerrainBlock, TerrainLodCache};

pub(super) use surface::filtered_terrain;

const LOD_LEVEL: u32 = 4;
pub(super) const LOD_Z_OFFSET: f32 = -8.0;

/// Most LOD chunks to queue for spawn in one frame.
const SPAWN_PER_FRAME: usize = 1;
pub(super) const LOD_FADE_SECONDS: f32 = 1.0;
pub(super) const LOD_FADE_WAIT: f32 = 0.2;

/// Distance where object LOD blocks stop loading.
///
/// This is the reference engine's `--lod-distance`, the game's
/// `fBlockLoadDistance`. It draws the full block, not only its long-range
/// subset.
const OBJECT_BLOCK_DISTANCE: f32 = 125_000.0;

/// One queued LOD chunk request.
#[derive(Clone)]
pub(super) struct LodRequest {
    /// NIF path.
    pub(super) path: String,

    /// Extra translation added to the NIF root.
    pub(super) extra: Vec3,

    /// Cell filter.
    pub(super) filter: Filter,

    /// Whether this chunk fades in when it first appears.
    pub(super) fade_in: bool,

    /// Chunk this request replaces once it has spawned.
    pub(super) replace: Option<Entity>,

    /// Generated terrain block, or `None` for a shipped NIF chunk.
    pub(super) generated: Option<TerrainBlock>,
}

impl LodRequest {
    /// Orders replacements first, then by distance, with terrain before objects.
    pub(super) fn order(&self, center: CellCoord) -> (i64, u8, u8) {
        let (x, y) = self.filter.base();
        let kind = match self.filter.kind {
            LodKind::Terrain => 0,
            LodKind::Object => 1,
        };
        // Nearest first is the player-visible order. A replacement still wins
        // against a new chunk at the same distance, so an old chunk is never
        // left overlapping newer full-detail geometry.
        let replacement = u8::from(self.replace.is_none());

        (
            ring_distance(CellCoord::new(x, y), center),
            replacement,
            kind,
        )
    }
}

/// The current crossfade between two LOD levels.
#[derive(Resource)]
pub(super) struct LodTransition {
    /// Fade progress, 0 at the old level and 1 at the new one.
    pub(super) progress: f32,

    /// A crossfade is running.
    pub(super) active: bool,

    /// Seconds spent waiting for replacements to spawn.
    pub(super) waited: f32,

    /// Chunks that became obsolete during a crossfade; the next one removes them.
    pub(super) deferred: BTreeSet<Entity>,
}

impl Default for LodTransition {
    fn default() -> Self {
        Self {
            progress: 1.0,
            active: false,
            waited: 0.0,
            deferred: BTreeSet::new(),
        }
    }
}

/// LOD chunks waiting for an incremental spawn.
#[derive(Resource, Default)]
pub(super) struct LodPending {
    /// Requests in spawn order.
    pub(super) requests: Vec<LodRequest>,

    /// Worldspace whose object-block lists are cached.
    world: Option<String>,

    /// Cached full object-block coordinates.
    blocks: BTreeSet<(i32, i32)>,

    /// Cached high-priority object-block coordinates.
    high: BTreeSet<(i32, i32)>,
}

impl LodPending {
    /// Returns whether every queued chunk has been spawned.
    #[must_use]
    pub(super) fn is_empty(&self) -> bool {
        self.requests.is_empty()
    }

    /// Drops every queued chunk when the ring is replaced.
    pub(super) fn clear(&mut self) {
        self.requests.clear();
    }

    /// Returns the object-block lists, caching one worldspace.
    fn blocks_for(&mut self, source: &AssetSource, world: &str) -> BlockSets {
        if self.world.as_deref() != Some(world) {
            self.world = Some(world.to_string());

            let sets = block_sets(source, world);
            self.blocks = sets.full;
            self.high = sets.high;
        }

        BlockSets {
            full: self.blocks.clone(),
            high: self.high.clone(),
        }
    }
}

/// Returns the visible terrain blocks for one cell, nearest first.
pub(super) fn visible_blocks(
    source: &AssetSource,
    world: &str,
    coord: CellCoord,
) -> Vec<TerrainBlock> {
    terrain::visible_blocks(source, world, coord)
}

/// Returns the level-4 terrain block base containing one cell.
pub(super) fn level4_base(
    source: &AssetSource,
    world: &str,
    coord: CellCoord,
) -> Option<(i32, i32)> {
    terrain::level4_base(source, world, coord)
}

/// Queues the LOD around an exterior target cell.
pub(super) fn queue_for_target(
    source: &AssetSource,
    worldspace: Option<&Worldspace>,
    cell: &LocatedCell,
    pending: &mut LodPending,
    terrain_drawn: &Arc<DrawnCells>,
    object_drawn: &Arc<DrawnCells>,
    cache: &TerrainLodCache,
) {
    let CellSpace::Exterior { coord } = cell.space else {
        return;
    };

    pending.requests = requests(
        source,
        worldspace,
        coord,
        pending,
        terrain_drawn,
        object_drawn,
        cache,
    );
}

/// How one `spawn_next` call spends its frame budget.
pub(super) struct SpawnOptions<'a> {
    /// LOD centre.
    pub(super) center: CellCoord,

    /// Time allowed for this frame.
    pub(super) budget: Duration,

    /// Prepared model paths.
    pub(super) prefetch: &'a ModelPrefetch,

    /// Generated terrain cache.
    pub(super) cache: &'a mut TerrainLodCache,

    /// Background cached-block loads.
    pub(super) terrain_prefetch: &'a mut crate::cell::load::terrain_lod::TerrainBlockPrefetch,
}

/// Spawns queued LOD chunks until the time budget is exhausted.
pub(super) fn spawn_next(
    commands: &mut Commands,
    source: &AssetSource,
    world: &mut LoadWorld<'_>,
    pending: &mut LodPending,
    options: SpawnOptions<'_>,
) -> bool {
    let started = Instant::now();
    let mut spawned = 0;

    while started.elapsed() < options.budget && spawned < SPAWN_PER_FRAME {
        let Some(order) = pending
            .requests
            .first()
            .map(|request| request.order(options.center))
        else {
            break;
        };
        let Some(index) = pending.requests.iter().position(|request| {
            request.order(options.center) == order
                && match &request.generated {
                    Some(block) => options.terrain_prefetch.is_ready(block),
                    None => AssetPath::model(&request.path)
                        .map_or(true, |path| options.prefetch.path_ready(&path)),
                }
        }) else {
            break;
        };
        let request = pending.requests.remove(index);
        let replace = request.replace;
        let resources = crate::cell::load::terrain_lod::SpawnResources {
            source,
            output: &mut world.output,
            assets: &mut world.assets,
            cache: &mut *options.cache,
            prefetch: &mut *options.terrain_prefetch,
        };

        if request::spawn(commands, resources, request)
            && let Some(old) = replace
        {
            commands.entity(old).despawn();
        }

        spawned += 1;
    }

    !pending.requests.is_empty()
}

/// Drawn-cell masks used while building requests.
struct DrawnMasks<'a> {
    /// Cells whose full-detail terrain is visible.
    terrain: &'a Arc<DrawnCells>,

    /// Cells whose full-detail objects are loaded and faded in.
    object: &'a Arc<DrawnCells>,
}

/// Builds every LOD request for one exterior cell.
pub(super) fn requests(
    source: &AssetSource,
    worldspace: Option<&Worldspace>,
    coord: CellCoord,
    pending: &mut LodPending,
    terrain_drawn: &Arc<DrawnCells>,
    object_drawn: &Arc<DrawnCells>,
    cache: &TerrainLodCache,
) -> Vec<LodRequest> {
    let Some(worldspace) = worldspace else {
        return Vec::new();
    };
    let Some(name) = worldspace.editor_id.as_deref() else {
        return Vec::new();
    };
    let name = name.to_ascii_lowercase();
    let Some(settings) = load_settings(source, &name) else {
        return Vec::new();
    };

    if !settings.contains(coord.x, coord.y) {
        return Vec::new();
    }

    let level = LOD_LEVEL.clamp(settings.min_level.max(1), settings.max_level.max(1));
    let Ok(level_cells) = i32::try_from(level) else {
        return Vec::new();
    };
    let sets = pending.blocks_for(source, &name);
    let masks = DrawnMasks {
        terrain: terrain_drawn,
        object: object_drawn,
    };
    let requests = collect_requests(&name, settings, level_cells, masks, coord, &sets, cache);

    info!(
        world = %name,
        level,
        requests = requests.len(),
        "distant LOD queued"
    );

    requests
}

/// Builds all layers once, farthest first, without duplicate paths.
fn collect_requests(
    name: &str,
    settings: DlodSettings,
    level: i32,
    masks: DrawnMasks<'_>,
    coord: CellCoord,
    sets: &BlockSets,
    cache: &TerrainLodCache,
) -> Vec<LodRequest> {
    let objects = object_requests(name, level, masks.object, coord, sets);
    let terrain = terrain::requests(name, settings, masks.terrain, coord, cache);
    let mut requests = Vec::new();
    let mut seen = BTreeSet::new();

    for request in objects.into_iter().chain(terrain) {
        if seen.insert(request.path.clone()) {
            requests.push(request);
        }
    }

    requests
}

/// Builds object requests, farthest first.
fn object_requests(
    world: &str,
    level: i32,
    drawn: &Arc<DrawnCells>,
    coord: CellCoord,
    sets: &BlockSets,
) -> Vec<LodRequest> {
    let distance2_limit = OBJECT_BLOCK_DISTANCE * OBJECT_BLOCK_DISTANCE;
    let mut blocks: Vec<(i32, i32, bool)> = sets.full.iter().map(|&(x, y)| (x, y, false)).collect();
    blocks.extend(
        sets.high
            .iter()
            .filter(|coord| !sets.full.contains(coord))
            .map(|&(x, y)| (x, y, true)),
    );

    let mut found = Vec::new();

    for (x, y, high) in blocks {
        let distance2 = square_distance2(coord, (x, y), level);

        if distance2 <= distance2_limit {
            found.push((
                distance2,
                object_request(world, level, Block { x, y, high }, drawn),
            ));
        }
    }

    found.sort_by(|a, b| b.0.total_cmp(&a.0));

    found.into_iter().map(|(_, request)| request).collect()
}

/// Builds one object request.
fn object_request(world: &str, level: i32, block: Block, drawn: &Arc<DrawnCells>) -> LodRequest {
    let priority = if block.high { ".high" } else { "" };

    LodRequest {
        path: format!(
            "meshes\\landscape\\lod\\{world}\\blocks\\{world}.level{level}{priority}.x{}.y{}.nif",
            block.x, block.y
        ),
        // The block NIF already carries its own world translation.
        extra: Vec3::new(0.0, LOD_Z_OFFSET, 0.0),
        filter: Filter {
            kind: LodKind::Object,
            mask: ChunkMask::new((block.x, block.y), level, drawn),
        },
        fade_in: false,
        replace: None,
        generated: None,
    }
}

/// Returns the full and high-priority object-block coordinates.
fn block_sets(source: &AssetSource, world: &str) -> BlockSets {
    let Ok(dir) = AssetPath::parse(&format!("meshes\\landscape\\lod\\{world}\\blocks")) else {
        return BlockSets::default();
    };
    let paths = source.list_recursive(&dir).unwrap_or_default();
    let mut sets = BlockSets::default();

    for path in &paths {
        let Some(coord) = block_coord(path.as_str()) else {
            continue;
        };

        if path.as_str().contains(".high.") {
            sets.high.insert(coord);
        } else {
            sets.full.insert(coord);
        }
    }

    sets
}

/// Reads one worldspace's `DLODSettings` file.
fn load_settings(source: &AssetSource, world: &str) -> Option<DlodSettings> {
    let path = AssetPath::parse(&format!("lodsettings\\{world}.dlodsettings")).ok()?;
    let bytes = match source.open(&path) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return None,
        Err(error) => {
            warn!(%error, "DLODSettings could not be read");

            return None;
        }
    };

    match DlodSettings::parse(&bytes) {
        Ok(settings) => Some(settings),
        Err(error) => {
            warn!(%error, "DLODSettings could not be parsed");

            None
        }
    }
}

/// Extracts `(x, y)` from a LOD block filename.
fn block_coord(name: &str) -> Option<(i32, i32)> {
    let mut parts = name.rsplit('.');
    let _extension = parts.next()?;
    let y = parts.next()?.strip_prefix('y')?.parse().ok()?;
    let x = parts.next()?.strip_prefix('x')?.parse().ok()?;

    Some((x, y))
}

#[cfg(test)]
mod tests;
