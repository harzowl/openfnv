//! Reusable per-cell and persistent-reference scene chunks.

use std::collections::{BTreeMap, HashSet};

use openfnv_core::FormId;
use openfnv_formats_dds::Dds;
use openfnv_world::{CellHandle, ReferenceHandle, World};

pub(crate) use super::chunk_snapshot::ChunkSnapshot;
pub(in crate::scene) use super::chunk_static::default_material;
use super::fade::ModelFade;
use super::world::SceneMesh;

/// Stable identity of one cached scene chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum ChunkKey {
    /// Terrain and statics owned by one cell.
    Cell {
        /// FormID of the cell that owns the terrain and statics.
        cell: FormId,

        /// Digest of the cell's terrain layers and shared boundary owner data.
        terrain: u64,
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
        handle: CellHandle,
    },

    /// A persistent reference filtered by position.
    Reference {
        /// Stable key for reuse across windows.
        key: ChunkKey,

        /// World handle of the placed reference.
        handle: ReferenceHandle,
    },
}

/// Extracted scene data for one reusable cell or persistent-reference chunk.
pub(crate) struct SceneChunk {
    /// Stable key used to reuse the chunk across window changes.
    pub(crate) key: ChunkKey,

    /// Terrain first within the chunk, then placed statics.
    pub(crate) meshes: Vec<SceneMesh>,

    /// Model fade data parallel to `meshes`; `None` for terrain and imposters.
    pub(crate) fades: Vec<Option<ModelFade>>,

    /// Owning imposter reference FormID parallel to `meshes`.
    pub(crate) imposters: Vec<Option<FormId>>,

    /// Texture sources indexed by [`SceneMesh::texture`].
    pub(crate) textures: Vec<Dds>,

    /// Number of leading terrain meshes in this chunk.
    pub(crate) terrain: usize,

    /// Textured draws that resolved a real image.
    pub(crate) textured: usize,

    /// Models skipped because they failed to load.
    pub(crate) skipped: usize,

    /// Missing texture paths and draw counts for diagnostics.
    pub(crate) missing_textures: BTreeMap<String, usize>,
}

impl SceneChunk {
    /// Starts an empty chunk with its stable key.
    pub(crate) fn new(key: ChunkKey) -> Self {
        Self {
            key,
            meshes: Vec::new(),
            fades: Vec::new(),
            imposters: Vec::new(),
            textures: Vec::new(),
            terrain: 0,
            textured: 0,
            skipped: 0,
            missing_textures: BTreeMap::new(),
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

        sources.push(ChunkSource::Cell { cell: form, handle });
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
            handle,
        });
    }

    sources
}

#[cfg(test)]
mod tests {
    use openfnv_core::Radians;
    use openfnv_data::{
        BaseLayer, Cell as CellData, CellGrid, Landscape, Named, Position, Quadrant, RecordKind,
        Reference as ReferenceData, Rotation, Transform, Worldspace,
    };
    use openfnv_world::World;

    use super::*;

    /// Builds an empty world with one worldspace.
    fn world_with_space() -> (World, openfnv_world::FormHandle) {
        let mut world = World::new();
        let space = world
            .add_form(FormId::from_raw(0x800), RecordKind::Worldspace, 0)
            .expect("space");
        world
            .set_worldspace(
                space,
                Worldspace {
                    named: Named::default(),
                    ..Worldspace::default()
                },
            )
            .expect("space data");

        (world, space)
    }

    /// Adds one exterior cell at a grid coordinate.
    fn add_cell(world: &mut World, space: openfnv_world::FormHandle, raw: u32, x: i32, y: i32) {
        let form = world
            .add_form(FormId::from_raw(raw), RecordKind::Cell, 0)
            .expect("cell");
        world
            .add_cell(
                form,
                CellData {
                    grid: Some(CellGrid { x, y }),
                    ..CellData::default()
                },
                Some(space),
            )
            .expect("cell data");
    }

    /// Builds two adjacent exterior cells in one worldspace.
    fn cell_world() -> (World, openfnv_world::FormHandle) {
        let (mut world, space) = world_with_space();
        add_cell(&mut world, space, 0x900, 0, 0);
        add_cell(&mut world, space, 0x901, 1, 0);

        (world, space)
    }

    /// Adds a persistent reference inside the cell window.
    fn add_persistent_reference(world: &mut World, space: openfnv_world::FormHandle) {
        let persistent_form = world
            .add_form(FormId::from_raw(0x902), RecordKind::Cell, 0)
            .expect("persistent");
        let persistent = world
            .add_cell(persistent_form, CellData::default(), Some(space))
            .expect("persistent cell");
        let stat = world
            .add_form(FormId::from_raw(0x801), RecordKind::Static, 0)
            .expect("stat");
        let ref_form = world
            .add_form(FormId::from_raw(0xa00), RecordKind::Reference, 0)
            .expect("ref");
        let reference = ReferenceData {
            base: FormId::from_raw(0x801),
            transform: Transform::new(
                Position::from_xy(10.0, 10.0),
                Rotation::new(Radians::ZERO, Radians::ZERO, Radians::ZERO),
            ),
            scale: 1.0,
            initially_disabled: false,
            enable_parent: None,
            teleport: None,
            editor_id: Some("Ref".to_string()),
            ..Default::default()
        };
        world
            .place_reference(ref_form, stat, persistent, reference)
            .expect("persistent reference");
    }

    #[test]
    fn cell_chunk_digest_tracks_boundary_owner_layers() {
        let (mut world, _space) = cell_world();
        let west = world
            .cell_by_id(FormId::from_raw(0x900))
            .expect("west cell");
        let east = world
            .cell_by_id(FormId::from_raw(0x901))
            .expect("east cell");
        world
            .set_landscape(east, Landscape::default())
            .expect("east landscape");

        let key = |world: &World| {
            ChunkSnapshot::window(world, FormId::from_raw(0x901), 0)
                .expect("snapshot")
                .first()
                .map(|snapshot| snapshot.key)
        };
        let without_west = key(&world);
        world
            .set_landscape(
                west,
                Landscape {
                    base_layers: vec![BaseLayer {
                        texture: FormId::from_raw(0x100),
                        quadrant: Quadrant::BottomRight,
                    }],
                    ..Landscape::default()
                },
            )
            .expect("west landscape");

        let with_west = key(&world);
        world
            .set_landscape(
                west,
                Landscape {
                    base_layers: vec![BaseLayer {
                        texture: FormId::from_raw(0x200),
                        quadrant: Quadrant::BottomRight,
                    }],
                    ..Landscape::default()
                },
            )
            .expect("changed west landscape");

        let changed_west = key(&world);

        assert_ne!(without_west, with_west);
        assert_ne!(with_west, changed_west);
    }

    #[test]
    fn window_chunk_sources_keep_cell_and_persistent_order() {
        let (mut world, space) = cell_world();
        add_persistent_reference(&mut world, space);

        let sources = ChunkSource::window(&world, FormId::from_raw(0x900), 1).expect("sources");
        let keys: Vec<ChunkKey> = ChunkSnapshot::window(&world, FormId::from_raw(0x900), 1)
            .expect("snapshots")
            .into_iter()
            .map(|snapshot| snapshot.key)
            .collect();

        assert_eq!(sources.len(), 3);
        assert_eq!(keys.len(), 3);
        assert_eq!(
            keys[0],
            ChunkKey::Cell {
                cell: FormId::from_raw(0x900),
                terrain: 0,
            }
        );
        assert_eq!(
            keys[1],
            ChunkKey::Cell {
                cell: FormId::from_raw(0x901),
                terrain: 0,
            }
        );
        assert_eq!(
            keys[2],
            ChunkKey::Reference {
                reference: FormId::from_raw(0xa00)
            }
        );
        assert!(world.cell_in_grid(space, 0, 0).is_some());
    }

    #[test]
    fn window_chunk_sources_order_cells_center_out() {
        let (mut world, space) = world_with_space();

        for (raw, x, y) in [(0x905, 2, 0), (0x904, -1, 1), (0x903, 1, 0), (0x902, 0, 0)] {
            add_cell(&mut world, space, raw, x, y);
        }

        let keys: Vec<ChunkKey> = ChunkSnapshot::window(&world, FormId::from_raw(0x902), 2)
            .expect("snapshots")
            .into_iter()
            .map(|snapshot| snapshot.key)
            .collect();
        let cells: Vec<u32> = keys
            .into_iter()
            .filter_map(|key| match key {
                ChunkKey::Cell { cell, .. } => Some(cell.raw()),
                ChunkKey::Reference { .. } => None,
            })
            .collect();

        assert_eq!(cells, vec![0x902, 0x903, 0x904, 0x905]);
    }
}
