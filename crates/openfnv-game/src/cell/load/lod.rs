//! Distance-terrain and object LOD blocks for the target worldspace.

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

pub(super) use self::surface::rebuild_chunk;
use self::types::{Block, BlockSets, ChunkMask, LodKind, square_distance2};
pub(super) use self::types::{DrawnCells, Filter, LodChunk};
pub(super) use self::types::{LodFade, LodFadeState, at_rest_range, drawn_range};
use super::super::query::LocatedCell;
use super::super::target::{CellCoord, CellSpace};
use super::{AssetWorld, CellOutput};

const LOD_LEVEL: u32 = 4;
pub(super) const LOD_Z_OFFSET: f32 = -8.0;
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

    /// New chunks fade in instead of appearing fully drawn.
    pub(super) fade_in: bool,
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

/// Queues the LOD around an exterior target cell.
pub(super) fn queue_for_target(
    source: &AssetSource,
    worldspace: Option<&Worldspace>,
    cell: &LocatedCell,
    pending: &mut LodPending,
    drawn: &Arc<DrawnCells>,
) {
    let CellSpace::Exterior { coord } = cell.space else {
        return;
    };

    pending.requests = requests(source, worldspace, coord, pending, drawn);
}

/// Spawns queued LOD chunks until the time budget is exhausted.
pub(super) fn spawn_next(
    commands: &mut Commands,
    source: &AssetSource,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    pending: &mut LodPending,
    budget: Duration,
) -> bool {
    let started = Instant::now();

    while started.elapsed() < budget {
        let Some(request) = pending.requests.pop() else {
            break;
        };

        spawn_request(commands, source, output, assets, request, pending.fade_in);
    }

    !pending.requests.is_empty()
}

/// Builds every LOD request for one exterior cell.
pub(super) fn requests(
    source: &AssetSource,
    worldspace: Option<&Worldspace>,
    coord: CellCoord,
    pending: &mut LodPending,
    drawn: &Arc<DrawnCells>,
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
    let requests = collect_requests(&name, settings, level_cells, drawn, coord, &sets);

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
    drawn: &Arc<DrawnCells>,
    coord: CellCoord,
    sets: &BlockSets,
) -> Vec<LodRequest> {
    let objects = object_requests(name, level, drawn, coord, sets);
    let terrain = terrain::requests(name, settings, drawn, coord);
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
    }
}

/// Spawns one queued request.
fn spawn_request(
    commands: &mut Commands,
    source: &AssetSource,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    request: LodRequest,
    fade_in: bool,
) -> bool {
    surface::spawn_lod(commands, source, output, assets, request, fade_in)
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
