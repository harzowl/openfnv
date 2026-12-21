use openfnv_core::Radians;
use openfnv_data::{
    BaseLayer, Cell as CellData, CellGrid, Landscape, Named, Position, Quadrant, RecordKind,
    Reference as ReferenceData, Rotation, Transform, Worldspace,
};
use openfnv_world::World;

use super::*;

/// World with one worldspace form used by chunk source tests.
struct TestWorld {
    /// Test world state.
    world: World,

    /// Worldspace form handle.
    space: openfnv_world::FormHandle,
}

/// Builds an empty world with one worldspace.
fn world_with_space() -> TestWorld {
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

    TestWorld { world, space }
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
fn cell_world() -> TestWorld {
    let TestWorld { mut world, space } = world_with_space();
    add_cell(&mut world, space, 0x900, 0, 0);
    add_cell(&mut world, space, 0x901, 1, 0);

    TestWorld { world, space }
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
        metadata: openfnv_data::ReferenceMetadata {
            scale: 1.0,
            initially_disabled: false,
            ..Default::default()
        },
        enable_parent: None,
        teleport: None,
        editor_id: Some("Ref".to_string()),
        ..Default::default()
    };
    world
        .place_reference(ref_form, stat, persistent, reference)
        .expect("persistent reference");
}

/// Builds a west-owner landscape with one bottom-right base layer.
fn west_base_landscape(texture: u32) -> Landscape {
    Landscape {
        base_layers: vec![BaseLayer {
            texture: FormId::from_raw(texture),
            quadrant: Quadrant::BottomRight,
        }],
        ..Landscape::default()
    }
}

#[test]
fn cell_chunk_digest_tracks_boundary_owner_layers() {
    let TestWorld {
        mut world,
        space: _space,
    } = cell_world();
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
        .set_landscape(west, west_base_landscape(0x100))
        .expect("west landscape");

    let with_west = key(&world);
    world
        .set_landscape(west, west_base_landscape(0x200))
        .expect("changed west landscape");

    let changed_west = key(&world);

    assert_ne!(without_west, with_west);
    assert_ne!(with_west, changed_west);
}

#[test]
fn window_chunk_sources_keep_cell_and_persistent_order() {
    let TestWorld { mut world, space } = cell_world();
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
            terrain: TerrainDigest::new(0),
        }
    );
    assert_eq!(
        keys[1],
        ChunkKey::Cell {
            cell: FormId::from_raw(0x901),
            terrain: TerrainDigest::new(0),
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
    let TestWorld { mut world, space } = world_with_space();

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
