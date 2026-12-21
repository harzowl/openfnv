//! Reusable per-cell and persistent-reference scene chunks.

use std::collections::{BTreeMap, HashSet};

use openfnv_core::FormId;
use openfnv_formats_dds::Dds;
use openfnv_world::{CellHandle, ReferenceHandle, World};

pub(crate) use super::chunk_snapshot::ChunkSnapshot;
pub(in crate::scene) use super::chunk_static::default_material;
use super::fade::ModelFade;
use super::world::SceneMesh;

/// Digest of a cell's terrain layers and shared boundary owner data.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct TerrainDigest {
    /// Hash digest value.
    digest: u64,
}

impl TerrainDigest {
    /// Builds a terrain digest from its hash value.
    #[must_use]
    pub(crate) const fn new(digest: u64) -> Self {
        Self { digest }
    }

    /// Returns the digest hash value for tests.
    #[cfg(test)]
    #[must_use]
    pub(crate) const fn value(self) -> u64 {
        self.digest
    }
}

/// World cell handle selected for one chunk source.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CellSourceHandle {
    /// World cell arena handle.
    handle: CellHandle,
}

impl CellSourceHandle {
    /// Wraps a world cell handle.
    pub(crate) const fn new(handle: CellHandle) -> Self {
        Self { handle }
    }

    /// Returns the wrapped world cell handle.
    pub(crate) const fn handle(self) -> CellHandle {
        self.handle
    }
}

/// World reference handle selected for one chunk source.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ReferenceSourceHandle {
    /// World reference arena handle.
    handle: ReferenceHandle,
}

impl ReferenceSourceHandle {
    /// Wraps a world reference handle.
    pub(crate) const fn new(handle: ReferenceHandle) -> Self {
        Self { handle }
    }

    /// Returns the wrapped world reference handle.
    pub(crate) const fn handle(self) -> ReferenceHandle {
        self.handle
    }
}

/// Stable identity of one cached scene chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum ChunkKey {
    /// Terrain and statics owned by one cell.
    Cell {
        /// FormID of the cell that owns the terrain and statics.
        cell: FormId,

        /// Digest of the cell's terrain layers and shared boundary owner data.
        terrain: TerrainDigest,
    },

    /// One persistent reference outside the loaded cell window.
    Reference {
        /// FormID of the placed persistent reference.
        reference: FormId,
    },
}

/// One source selected for a window chunk build.
#[derive(Debug, Clone, Copy)]
pub(crate) enum ChunkSource {
    /// A cell with its terrain and ordered references.
    Cell {
        /// FormID of the cell that owns the terrain and statics.
        cell: FormId,

        /// World handle of the cell.
        handle: CellSourceHandle,
    },

    /// A persistent reference filtered by position.
    Reference {
        /// Stable key for reuse across windows.
        key: ChunkKey,

        /// World handle of the placed reference.
        handle: ReferenceSourceHandle,
    },
}

/// Extracted meshes, textures and diagnostics shared by static collection and chunks.
#[derive(Default)]
pub(crate) struct ChunkContents {
    /// Terrain first within the chunk, then placed statics.
    pub(crate) meshes: Vec<SceneMesh>,

    /// Model fade data parallel to `meshes`; `None` for terrain and imposters.
    pub(crate) fades: Vec<Option<ModelFade>>,

    /// Owning imposter reference FormID parallel to `meshes`.
    pub(crate) imposters: Vec<Option<FormId>>,

    /// Texture sources indexed by [`SceneMesh::texture`].
    pub(crate) textures: Vec<Dds>,

    /// Textured draws that resolved a real image.
    pub(crate) textured: usize,

    /// Models skipped because they failed to load.
    pub(crate) skipped: usize,

    /// Missing texture paths and draw counts for diagnostics.
    pub(crate) missing_textures: BTreeMap<String, usize>,
}

impl ChunkContents {
    /// Appends one mesh with its parallel fade and imposter records.
    pub(crate) fn push_mesh(
        &mut self,
        mesh: SceneMesh,
        fade: Option<ModelFade>,
        imposter: Option<FormId>,
    ) {
        self.meshes.push(mesh);
        self.fades.push(fade);
        self.imposters.push(imposter);
        debug_assert_eq!(self.meshes.len(), self.fades.len());
        debug_assert_eq!(self.meshes.len(), self.imposters.len());
    }

    /// Records one draw that resolved a real texture.
    pub(crate) fn record_textured(&mut self) {
        self.textured += 1;
    }

    /// Records one model skipped after it failed to load.
    pub(crate) fn record_skipped(&mut self) {
        self.skipped += 1;
    }

    /// Records one missing texture path occurrence.
    pub(crate) fn record_missing_texture(&mut self, path: &str) {
        *self.missing_textures.entry(path.to_string()).or_default() += 1;
    }

    /// Merges another contents set, rebasing its mesh texture indices.
    pub(crate) fn absorb(&mut self, other: Self) {
        let offset = self.textures.len();
        let texture_count = other.textures.len();

        self.textures.extend(other.textures);
        self.textured += other.textured;
        self.skipped += other.skipped;

        for (path, count) in other.missing_textures {
            *self.missing_textures.entry(path).or_default() += count;
        }

        for ((mut mesh, fade), imposter) in other
            .meshes
            .into_iter()
            .zip(other.fades)
            .zip(other.imposters)
        {
            mesh.texture = mesh.texture.map(|index| offset + index);
            self.push_mesh(mesh, fade, imposter);
        }

        debug_assert_eq!(self.textures.len(), offset + texture_count);
    }
}

/// Number of leading terrain meshes in one scene chunk.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct TerrainSpan {
    /// Leading terrain mesh count.
    count: usize,
}

impl TerrainSpan {
    /// Records one more leading terrain mesh.
    pub(crate) fn increment(&mut self) {
        self.count += 1;
    }
}

/// Extracted scene data for one reusable cell or persistent-reference chunk.
pub(crate) struct SceneChunk {
    /// Stable key used to reuse the chunk across window changes.
    pub(crate) key: ChunkKey,

    /// Extracted meshes, textures and diagnostics.
    pub(crate) contents: ChunkContents,

    /// Number of leading terrain meshes in this chunk.
    pub(crate) terrain: TerrainSpan,
}

impl SceneChunk {
    /// Starts an empty chunk with its stable key.
    pub(crate) fn new(key: ChunkKey) -> Self {
        Self {
            key,
            contents: ChunkContents::default(),
            terrain: TerrainSpan::default(),
        }
    }
}

impl ChunkSource {
    /// Lists the chunks needed by one window in center-out deterministic order.
    ///
    /// Cell chunks are ordered from the centre cell outward by squared grid
    /// distance, followed by persistent references that fall inside the window
    /// but belong outside its cells, also ordered from the centre outward. The
    /// worker prepares and the stream spawns chunks in this order so the cell
    /// under the player arrives before distant cells in the same window.
    #[must_use]
    pub(crate) fn window(world: &World, cell: FormId, radius: i32) -> Option<Vec<Self>> {
        let center = world.cell_by_id(cell)?;
        let center_grid = world.cell(center).and_then(openfnv_world::Cell::grid);
        let ordered = ordered_cell_sources(world, center, radius, center_grid);
        let mut sources = ordered.sources;

        sources.extend(ordered_reference_sources(
            world,
            center,
            radius,
            center_grid,
            &ordered.in_cells,
        ));

        Some(sources)
    }
}

/// Returns squared grid distance between two cell coordinates.
fn grid_distance(origin: openfnv_data::CellGrid, grid: openfnv_data::CellGrid) -> i64 {
    let dx = i64::from(grid.x) - i64::from(origin.x);
    let dy = i64::from(grid.y) - i64::from(origin.y);

    dx * dx + dy * dy
}

/// Sorts items from the center cell outward using their grid coordinate.
fn sort_center_out<T>(
    items: Vec<T>,
    center_grid: openfnv_data::CellGrid,
    grid_of: impl Fn(&T) -> Option<openfnv_data::CellGrid>,
) -> Vec<T> {
    let mut ordered: Vec<(usize, T)> = items.into_iter().enumerate().collect();

    ordered.sort_by_key(|(order, item)| {
        let distance = grid_of(item).map_or(i64::MAX, |grid| grid_distance(center_grid, grid));

        (distance, *order)
    });

    ordered.into_iter().map(|(_, item)| item).collect()
}

/// Ordered cell chunk sources and the reference handles covered by those cells.
struct OrderedCellSources {
    /// Cell chunks ordered from the center cell outward.
    sources: Vec<ChunkSource>,

    /// References owned by the selected cells for outside-reference filtering.
    in_cells: HashSet<openfnv_world::ReferenceHandle>,
}

/// Orders a window's cell chunks from the center cell outward.
fn ordered_cell_sources(
    world: &World,
    center: openfnv_world::CellHandle,
    radius: i32,
    center_grid: Option<openfnv_data::CellGrid>,
) -> OrderedCellSources {
    let cells = world.cells_around(center, radius);
    let ordered = match center_grid {
        Some(center_grid) => sort_center_out(cells, center_grid, |handle| {
            world.cell(*handle).and_then(openfnv_world::Cell::grid)
        }),
        None => cells,
    };
    let mut sources = Vec::new();
    let mut in_cells = HashSet::new();

    for handle in ordered {
        let Some(cell) = world.cell(handle) else {
            continue;
        };

        in_cells.extend(cell.references().iter().copied());

        let Some(form) = world.form_data(cell.form()).map(openfnv_world::Form::id) else {
            continue;
        };

        sources.push(ChunkSource::Cell {
            cell: form,
            handle: CellSourceHandle::new(handle),
        });
    }

    OrderedCellSources { sources, in_cells }
}

/// Orders persistent references outside loaded cell lists from the center outward.
fn ordered_reference_sources(
    world: &World,
    center: openfnv_world::CellHandle,
    radius: i32,
    center_grid: Option<openfnv_data::CellGrid>,
    in_cells: &HashSet<openfnv_world::ReferenceHandle>,
) -> Vec<ChunkSource> {
    let references = world.references_in_window(center, radius);
    let ordered = match center_grid {
        Some(center_grid) => sort_center_out(references, center_grid, |handle| {
            world
                .reference(*handle)
                .map(|reference| reference.data().transform.position)
                .map(openfnv_data::CellGrid::containing)
        }),
        None => references,
    };
    let mut sources = Vec::new();

    for handle in ordered {
        if in_cells.contains(&handle) {
            continue;
        }

        let Some(reference) = world.reference(handle) else {
            continue;
        };
        let Some(form) = world
            .form_data(reference.form())
            .map(openfnv_world::Form::id)
        else {
            continue;
        };

        sources.push(ChunkSource::Reference {
            key: ChunkKey::Reference { reference: form },
            handle: ReferenceSourceHandle::new(handle),
        });
    }

    sources
}

#[cfg(test)]
#[path = "tests/chunk.rs"]
mod tests;
