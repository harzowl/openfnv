//! Distance-terrain and object LOD blocks for the target worldspace.

mod surface;
mod types;

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use bevy::prelude::*;
use openfnv_formats::asset::{AssetPath, AssetSource};
use openfnv_formats::esm::Worldspace;
use openfnv_formats::terrain::DlodSettings;
use tracing::{info, warn};

pub(super) use self::surface::rebuild_chunk;
use self::types::{Block, Grid, LoadedRange, Plan};
pub(super) use self::types::{Filter, LodChunk};
use super::super::query::LocatedCell;
use super::super::target::{CellCoord, CellSpace};
use super::{AssetWorld, CellOutput};

const LOD_LEVEL: u32 = 4;
const LOD_BLOCK_RADIUS: i32 = 3;
const LOD_BASE_LEVEL: u32 = 16;
const LOD_BASE_RADIUS: i32 = 3;
const LOD_HIGH_RADIUS: i32 = 64;
const LOD_Z_OFFSET: f32 = -8.0;
const LOD_BASE_OFFSET: f32 = -32.0;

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

/// LOD chunks waiting for an incremental spawn.
#[derive(Resource, Default)]
pub(super) struct LodPending {
    /// Requests in spawn order.
    pub(super) requests: Vec<LodRequest>,

    /// Worldspace whose high-block list is cached.
    world: Option<String>,

    /// Cached high-priority block coordinates.
    high: BTreeSet<(i32, i32)>,
}

impl LodPending {
    /// Returns whether every queued chunk has been spawned.
    #[must_use]
    pub(super) fn is_empty(&self) -> bool {
        self.requests.is_empty()
    }

    /// Returns the high-priority block list, caching one worldspace.
    fn high_for(&mut self, source: &AssetSource, world: &str) -> BTreeSet<(i32, i32)> {
        if self.world.as_deref() != Some(world) {
            self.world = Some(world.to_string());
            self.high = high_blocks(source, world);
        }

        self.high.clone()
    }
}

/// Queues the LOD around an exterior target cell.
pub(super) fn queue_for_target(
    source: &AssetSource,
    worldspace: Option<&Worldspace>,
    cell: &LocatedCell,
    pending: &mut LodPending,
) {
    let CellSpace::Exterior { coord } = cell.space else {
        return;
    };

    pending.requests = requests_at(source, worldspace, coord, pending);
}

/// Builds the LOD requests around an exterior cell.
pub(super) fn requests_at(
    source: &AssetSource,
    worldspace: Option<&Worldspace>,
    coord: CellCoord,
    pending: &mut LodPending,
) -> Vec<LodRequest> {
    build_requests(source, worldspace, coord, pending)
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

        spawn_request(commands, source, output, assets, request);
    }

    !pending.requests.is_empty()
}

/// Builds every LOD request for one exterior cell.
fn build_requests(
    source: &AssetSource,
    worldspace: Option<&Worldspace>,
    coord: CellCoord,
    pending: &mut LodPending,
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
    let high = pending
        .high_for(source, &name)
        .into_iter()
        .filter(|&(x, y)| {
            (x - coord.x).abs() <= LOD_HIGH_RADIUS && (y - coord.y).abs() <= LOD_HIGH_RADIUS
        })
        .collect();
    let plan = Plan {
        grid: Grid::new(coord, level_cells),
        loaded: LoadedRange::around(coord),
        high,
    };
    let mut requests = Vec::new();
    let mut seen = BTreeSet::new();

    for request in base_requests(&name, settings, &plan, coord)
        .into_iter()
        .chain(object_requests(&name, &plan))
        .chain(near_requests(&name, &plan))
    {
        if seen.insert(request.path.clone()) {
            requests.push(request);
        }
    }

    info!(
        world = %name,
        level,
        requests = requests.len(),
        "distant LOD queued"
    );

    requests
}

/// Builds the near terrain and high-priority object terrain requests.
fn near_requests(world: &str, plan: &Plan) -> Vec<LodRequest> {
    let mut requests = Vec::new();

    for dy in -LOD_BLOCK_RADIUS..=LOD_BLOCK_RADIUS {
        for dx in -LOD_BLOCK_RADIUS..=LOD_BLOCK_RADIUS {
            let coord = plan.grid.block(dx, dy);

            if coord == plan.grid.center() {
                continue;
            }

            requests.push(terrain_request(
                world,
                plan.grid.level,
                coord,
                LOD_Z_OFFSET,
                plan.loaded,
            ));
        }
    }

    for &coord in &plan.high {
        requests.push(terrain_request(
            world,
            plan.grid.level,
            coord,
            LOD_Z_OFFSET,
            plan.loaded,
        ));
    }

    requests
}

/// Builds the coarse world-layer terrain requests.
fn base_requests(
    world: &str,
    settings: DlodSettings,
    plan: &Plan,
    coord: CellCoord,
) -> Vec<LodRequest> {
    let level = LOD_BASE_LEVEL.clamp(settings.min_level.max(1), settings.max_level.max(1));
    let Ok(step) = i32::try_from(level) else {
        return Vec::new();
    };
    let base_x = coord.x.div_euclid(step) * step;
    let base_y = coord.y.div_euclid(step) * step;
    let west = i32::from(settings.south_west.0);
    let south = i32::from(settings.south_west.1);
    let east = i32::from(settings.north_east.0);
    let north = i32::from(settings.north_east.1);
    let mut requests = Vec::new();

    for dy in -LOD_BASE_RADIUS..=LOD_BASE_RADIUS {
        let y = base_y + dy * step;

        if !(south..=north).contains(&y) {
            continue;
        }

        for dx in -LOD_BASE_RADIUS..=LOD_BASE_RADIUS {
            let x = base_x + dx * step;

            if !(west..=east).contains(&x) {
                continue;
            }

            requests.push(terrain_request(
                world,
                step,
                (x, y),
                LOD_BASE_OFFSET,
                plan.loaded,
            ));
        }
    }

    requests
}

/// Builds the object-LOD requests.
fn object_requests(world: &str, plan: &Plan) -> Vec<LodRequest> {
    object_blocks(plan.grid, &plan.high)
        .into_iter()
        .map(|block| object_request(world, plan.grid.level, block, plan.loaded))
        .collect()
}

/// Builds one terrain request.
fn terrain_request(
    world: &str,
    level: i32,
    coord: (i32, i32),
    offset: f32,
    loaded: LoadedRange,
) -> LodRequest {
    let (x, y) = coord;

    LodRequest {
        path: format!("meshes\\landscape\\lod\\{world}\\{world}.level{level}.x{x}.y{y}.nif"),
        extra: Vec3::new(0.0, offset, 0.0),
        filter: Filter::Terrain {
            base: coord,
            level,
            loaded,
        },
    }
}

/// Builds one object request.
fn object_request(world: &str, level: i32, block: Block, loaded: LoadedRange) -> LodRequest {
    let priority = if block.high { ".high" } else { "" };

    LodRequest {
        path: format!(
            "meshes\\landscape\\lod\\{world}\\blocks\\{world}.level{level}{priority}.x{}.y{}.nif",
            block.x, block.y
        ),
        // The block NIF already carries its own world translation.
        extra: Vec3::new(0.0, LOD_Z_OFFSET, 0.0),
        filter: Filter::Object {
            base: (block.x, block.y),
            level,
            loaded,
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
) -> bool {
    surface::spawn_lod(
        commands,
        source,
        output,
        assets,
        request.path,
        request.extra,
        request.filter,
    )
}

/// Returns the high-priority object-block coordinates.
fn high_blocks(source: &AssetSource, world: &str) -> BTreeSet<(i32, i32)> {
    let Ok(dir) = AssetPath::parse(&format!("meshes\\landscape\\lod\\{world}\\blocks")) else {
        return BTreeSet::new();
    };
    let paths = source.list_recursive(&dir).unwrap_or_default();

    paths
        .iter()
        .filter(|path| path.as_str().contains(".high."))
        .filter_map(|path| block_coord(path.as_str()))
        .collect()
}

/// Returns every object block to load, with the high-priority flag applied.
fn object_blocks(grid: Grid, high: &BTreeSet<(i32, i32)>) -> Vec<Block> {
    let mut coords = BTreeSet::new();

    for &(x, y) in high {
        coords.insert((x, y));
    }

    for dy in -LOD_BLOCK_RADIUS..=LOD_BLOCK_RADIUS {
        for dx in -LOD_BLOCK_RADIUS..=LOD_BLOCK_RADIUS {
            let coord = grid.block(dx, dy);

            if coord != grid.center() {
                coords.insert(coord);
            }
        }
    }

    coords
        .into_iter()
        .map(|(x, y)| Block {
            x,
            y,
            high: high.contains(&(x, y)),
        })
        .collect()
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
mod tests {
    use super::*;

    #[test]
    fn level_four_blocks_cover_the_target_and_three_each_side() {
        let grid = Grid::new(CellCoord::new(-18, 0), 4);

        assert_eq!(grid.base_x, -20);
        assert_eq!(grid.block(3, 0).0, -8);
        assert_eq!(grid.block(-3, 0).0, -32);
        assert_eq!(grid.center(), (-20, 0));
    }

    #[test]
    fn loaded_range_covers_radius_three() {
        let range = LoadedRange::around(CellCoord::new(-18, 0));

        assert!(range.contains(-21, -3));
        assert!(range.contains(-15, 3));
        assert!(!range.contains(-22, 0));
    }

    #[test]
    fn object_requests_do_not_add_the_block_translation() {
        let loaded = LoadedRange::around(CellCoord::new(-14, 9));
        let request = object_request(
            "wastelandnv",
            4,
            Block {
                x: -16,
                y: 8,
                high: false,
            },
            loaded,
        );

        assert_eq!(request.extra.x, 0.0);
        assert_eq!(request.extra.z, 0.0);
        assert!(request.extra.y < 0.0);
    }

    #[test]
    fn parses_object_block_coordinates() {
        assert_eq!(
            block_coord("wastelandnv.level4.high.x-8.y20.nif"),
            Some((-8, 20))
        );
        assert_eq!(block_coord("wastelandnv.level4.x4.y-4.nif"), Some((4, -4)));
    }
}
