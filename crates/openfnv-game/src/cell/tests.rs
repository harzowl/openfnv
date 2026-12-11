//! Synthetic checks for target lookup, static selection, and spawn height.

use bevy::prelude::Vec3;
use openfnv_formats::FormId;
use openfnv_formats::esm::{
    LoadOrder, Plugin, RecordFlags, Reference, ReferencePlacement, Signature, Vector3,
};
use openfnv_formats::terrain::CELL_SIZE;

use super::query::{
    CellIndex, LocatedCell, build_cell_records, find_cell, find_cell_at, find_worldspace,
};
use super::spawn_point::{place_interior_spawn, spawn_position};
use super::static_models::reference_models;
use super::target::{CellCoord, CellSpace, CellTarget, FALLBACK_CELL};
use crate::{MovementConfig, PlayerSpawn};

/// A cell placed in the synthetic worldspace.
struct SyntheticCell<'a> {
    /// File-local FormID.
    id: u32,

    /// Editor ID used for matching.
    editor_id: &'a str,

    /// Grid X.
    x: i32,

    /// Grid Y.
    y: i32,
}

/// Builds a synthetic worldspace with the target and its east neighbour.
fn two_cells() -> Plugin {
    world_plugin(&[
        SyntheticCell {
            id: 0x0002_0000,
            editor_id: "Goodsprings",
            x: -18,
            y: 0,
        },
        SyntheticCell {
            id: 0x0002_0100,
            editor_id: "Neighbour",
            x: -17,
            y: 0,
        },
    ])
}

#[test]
fn finds_the_cell_by_editor_id() {
    let plugin = two_cells();
    let cell = target_cell(&plugin);

    assert_eq!(cell.editor_id.as_deref(), Some("Goodsprings"));
    assert_eq!(
        cell.space,
        CellSpace::Exterior {
            coord: CellCoord::TARGET
        }
    );
}

#[test]
fn falls_back_to_the_target_grid() {
    let plugin = world_plugin(&[SyntheticCell {
        id: 0x0002_0000,
        editor_id: "GridOnly",
        x: -18,
        y: 0,
    }]);
    let cell = target_cell(&plugin);

    assert_eq!(cell.editor_id.as_deref(), Some("GridOnly"));
    assert_eq!(
        cell.space,
        CellSpace::Exterior {
            coord: CellCoord::TARGET
        }
    );
}

#[test]
fn falls_back_to_the_target_form_id() {
    let plugin = world_plugin(&[SyntheticCell {
        id: FALLBACK_CELL.raw(),
        editor_id: "RenamedCell",
        x: -17,
        y: 1,
    }]);
    let cell = target_cell(&plugin);

    assert_eq!(cell.form_id, FALLBACK_CELL);
}

#[test]
fn finds_a_neighbour_by_grid() {
    let plugin = two_cells();
    let worldspace = find_worldspace(&plugin, &CellTarget::default())
        .expect("worldspace lookup succeeds")
        .expect("worldspace exists");
    let cell = find_cell_at(&plugin, Some(&worldspace), CellCoord::new(-17, 0))
        .expect("cell lookup succeeds")
        .expect("neighbour exists");

    assert_eq!(cell.editor_id.as_deref(), Some("Neighbour"));
    assert_eq!(
        cell.space,
        CellSpace::Exterior {
            coord: CellCoord::new(-17, 0)
        }
    );
}

#[test]
fn cell_index_finds_neighbours_without_a_scan() {
    let plugin = two_cells();
    let worldspace = find_worldspace(&plugin, &CellTarget::default())
        .expect("worldspace lookup succeeds")
        .expect("worldspace exists");
    let index = CellIndex::build(&plugin, Some(&worldspace)).expect("index builds");

    let cell = index
        .find(CellCoord::new(-17, 0))
        .expect("indexed neighbour exists");

    assert_eq!(cell.editor_id.as_deref(), Some("Neighbour"));
    assert!(index.find(CellCoord::new(0, 0)).is_none());
}

#[test]
fn finds_an_interior_cell_by_editor_id() {
    let plugin = interior_plugin();
    let target = CellTarget::new("WastelandNV", "GSProspectorSaloonInterior");
    let worldspace = find_worldspace(&plugin, &target)
        .expect("worldspace lookup succeeds")
        .expect("worldspace exists");
    let cell = find_cell(&plugin, &target, Some(&worldspace))
        .expect("cell lookup succeeds")
        .expect("interior cell exists");

    assert_eq!(
        cell.editor_id.as_deref(),
        Some("GSProspectorSaloonInterior")
    );
    assert_eq!(cell.space, CellSpace::Interior);
}

#[test]
fn interior_spawn_starts_at_the_cell_origin() {
    let movement = MovementConfig::default();
    let mut spawn = PlayerSpawn::default();

    place_interior_spawn(&mut spawn, &movement, None);

    assert_eq!(spawn.position.x, 0.0);
    assert_eq!(spawn.position.z, 0.0);
    assert_eq!(
        spawn.position.y,
        movement.capsule_radius + movement.capsule_half_height
    );
}

#[test]
fn record_index_assigns_children_to_their_cell() {
    let plugin = two_cells();
    let records = build_cell_records(&plugin);
    let target = records
        .get(&FormId::from_raw(0x0002_0000))
        .expect("target cell has children");

    assert!(target.iter().any(|info| info.signature == Signature::STAT));
    assert_eq!(records.len(), 2);
}

#[test]
fn world_points_map_to_their_cells() {
    let centre = CellCoord::TARGET.centre();
    let point = Vec3::new(centre.x, 0.0, -centre.y);

    assert_eq!(CellCoord::from_world(point), CellCoord::TARGET);
    assert_eq!(
        CellCoord::from_world(point + Vec3::X * CELL_SIZE),
        CellCoord::new(-17, 0)
    );
    assert_eq!(
        CellCoord::from_world(point + Vec3::Z * CELL_SIZE),
        CellCoord::new(-18, -1)
    );
}

#[test]
fn selects_static_models_and_skips_other_bases() {
    let order = LoadOrder::new(vec![static_plugin()]).expect("load order is valid");
    let plugin = &order.plugins()[0];
    let static_reference = reference(0x0000_0100, 0, [10.0, 20.0, 30.0]);
    let other_reference = reference(0x0000_0999, 0, [0.0, 0.0, 0.0]);
    let disabled_reference = reference(
        0x0000_0100,
        RecordFlags::INITIALLY_DISABLED,
        [0.0, 0.0, 0.0],
    );

    let models = reference_models(&order, plugin, &static_reference);

    assert_eq!(models.len(), 1);
    assert_eq!(models[0].path, "meshes\\rock.nif");
    assert_eq!(
        models[0].transform.translation,
        Vec3::new(10.0, 30.0, -20.0)
    );
    assert!(reference_models(&order, plugin, &other_reference).is_empty());
    assert!(reference_models(&order, plugin, &disabled_reference).is_empty());
}

#[test]
fn expands_a_static_collection_into_part_models() {
    let order = LoadOrder::new(vec![static_plugin()]).expect("load order is valid");
    let plugin = &order.plugins()[0];
    let collection = reference(0x0000_0300, 0, [0.0, 0.0, 0.0]);
    let models = reference_models(&order, plugin, &collection);

    assert_eq!(models.len(), 3);
    assert_eq!(models[0].path, "meshes\\rock.nif");
    assert_eq!(models[1].path, "meshes\\crate.nif");
    assert_eq!(models[2].path, "meshes\\crate.nif");
    assert_eq!(models[0].transform.translation, Vec3::new(10.0, 0.0, 0.0));
    assert_eq!(models[1].transform.translation, Vec3::new(-10.0, 0.0, 0.0));
    assert_eq!(models[2].transform.translation, Vec3::new(10.0, 0.0, 0.0));
    assert_eq!(models[2].transform.scale, Vec3::splat(2.0));
}

#[test]
fn selects_models_from_interactive_bases() {
    let order = LoadOrder::new(vec![static_plugin()]).expect("load order is valid");
    let plugin = &order.plugins()[0];
    let door = reference(0x0000_0400, 0, [0.0, 0.0, 0.0]);
    let chair = reference(0x0000_0401, 0, [0.0, 0.0, 0.0]);

    assert_eq!(reference_models(&order, plugin, &door).len(), 1);
    assert_eq!(reference_models(&order, plugin, &chair).len(), 1);
}

#[test]
fn spawn_height_sits_the_capsule_on_the_centre_sample() {
    let config = MovementConfig::default();
    let ground = 100.0;
    let position = spawn_position(CellCoord::TARGET, ground, &config);
    let centre = CellCoord::TARGET.centre();

    assert_eq!(
        position,
        Vec3::new(
            centre.x,
            ground + config.capsule_radius + config.capsule_half_height,
            -centre.y
        )
    );
}

/// Locates the default target cell in a synthetic plugin.
fn target_cell(plugin: &Plugin) -> LocatedCell {
    let target = CellTarget::default();
    let worldspace = find_worldspace(plugin, &target)
        .expect("worldspace lookup succeeds")
        .expect("worldspace exists");

    find_cell(plugin, &target, Some(&worldspace))
        .expect("cell lookup succeeds")
        .expect("target cell exists")
}

/// Builds a plugin with base records used by static selection.
fn static_plugin() -> Plugin {
    let rock = record(*b"STAT", 0x0000_0100, &sub(*b"MODL", b"meshes\\rock.nif\0"));
    let crate_model = record(
        *b"STAT",
        0x0000_0101,
        &sub(*b"MODL", b"meshes\\crate.nif\0"),
    );
    let collection_data = [
        sub(*b"ONAM", &0x0000_0100u32.to_le_bytes()),
        sub(*b"DATA", &placement(10.0, 0.0, 0.0)),
        sub(*b"ONAM", &0x0000_0101u32.to_le_bytes()),
        sub(
            *b"DATA",
            &[
                placement(-10.0, 0.0, 0.0),
                scaled_placement(10.0, 0.0, 0.0, 2.0),
            ]
            .concat(),
        ),
    ]
    .concat();
    let collection = record(*b"SCOL", 0x0000_0300, &collection_data);
    let door = record(*b"DOOR", 0x0000_0400, &sub(*b"MODL", b"meshes\\door.nif\0"));
    let chair = record(
        *b"FURN",
        0x0000_0401,
        &sub(*b"MODL", b"meshes\\chair.nif\0"),
    );
    let bytes = header(&[rock, crate_model, collection, door, chair].concat());

    Plugin::open("Base.esm", bytes).expect("synthetic plugin parses")
}

/// Builds a worldspace and its exterior cells in the documented group path.
fn world_plugin(cells: &[SyntheticCell<'_>]) -> Plugin {
    let world_id = 0x0001_0000;
    let worldspace = record(*b"WRLD", world_id, &sub(*b"EDID", b"WastelandNV\0"));
    let mut cell_bytes = Vec::new();

    for (index, cell) in cells.iter().enumerate() {
        let mut data = sub(*b"DATA", &[0]);
        data.extend(sub(*b"EDID", format!("{}\0", cell.editor_id).as_bytes()));
        data.extend(sub(*b"XCLC", &grid(cell.x, cell.y)));

        let child = record(
            *b"STAT",
            0x0000_0A00 + u32::try_from(index).expect("test cell index fits"),
            &sub(*b"MODL", b"meshes\\child.nif\0"),
        );
        cell_bytes.extend(record(*b"CELL", cell.id, &data));
        cell_bytes.extend(group(6, cell.id, &child));
    }

    let sub_block = group(5, grid_label(-18, 0), &cell_bytes);
    let block = group(4, grid_label(0, 0), &sub_block);
    let children = group(1, world_id, &block);
    let top = group(0, label(*b"WRLD"), &[worldspace, children].concat());

    Plugin::open("Base.esm", header(&top)).expect("synthetic worldspace parses")
}

/// Builds a worldspace with one interior cell under the interior group path.
fn interior_plugin() -> Plugin {
    let world_id = 0x0001_0000;
    let worldspace = record(*b"WRLD", world_id, &sub(*b"EDID", b"WastelandNV\0"));
    let cell_id = 0x0002_0000;
    let mut data = sub(*b"DATA", &[1]);
    data.extend(sub(*b"EDID", b"GSProspectorSaloonInterior\0"));

    let cell = record(*b"CELL", cell_id, &data);
    let child = record(
        *b"STAT",
        0x0000_0A00,
        &sub(*b"MODL", b"meshes\\chair.nif\0"),
    );
    let interior = group(2, 0, &[cell, group(6, cell_id, &child)].concat());
    let top = group(0, label(*b"CELL"), &[worldspace, interior].concat());

    Plugin::open("Base.esm", header(&top)).expect("synthetic interior parses")
}

/// Builds one reference value for selection tests.
fn reference(base: u32, flags: u32, position: [f32; 3]) -> Reference {
    Reference {
        form_id: FormId::from_raw(0x0000_0500),
        flags: RecordFlags::from_raw(flags),
        base: Some(FormId::from_raw(base)),
        placement: Some(ReferencePlacement {
            position: Vector3 {
                x: position[0],
                y: position[1],
                z: position[2],
            },
            rotation: Vector3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        }),
        scale: Some(1.0),
        enable_parent: None,
        teleport: None,
        map_marker: None,
        marker_radius: None,
    }
}

/// Packs a reference placement payload.
fn placement(x: f32, y: f32, z: f32) -> Vec<u8> {
    scaled_placement(x, y, z, 1.0)
}

fn scaled_placement(x: f32, y: f32, z: f32, scale: f32) -> Vec<u8> {
    [x, y, z, 0.0, 0.0, 0.0, scale]
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect()
}

/// Builds one subrecord.
fn sub(signature: [u8; 4], data: &[u8]) -> Vec<u8> {
    [
        signature.as_slice(),
        &(data.len() as u16).to_le_bytes(),
        data,
    ]
    .concat()
}

/// Builds one record.
fn record(signature: [u8; 4], form_id: u32, data: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend(signature);
    bytes.extend((data.len() as u32).to_le_bytes());
    bytes.extend(0u32.to_le_bytes());
    bytes.extend(form_id.to_le_bytes());
    bytes.extend(0u32.to_le_bytes());
    bytes.extend(15u16.to_le_bytes());
    bytes.extend(0u16.to_le_bytes());
    bytes.extend(data);
    bytes
}

/// Builds one group.
fn group(kind: i32, label: u32, children: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend(b"GRUP");
    bytes.extend(((children.len() + 24) as u32).to_le_bytes());
    bytes.extend(label.to_le_bytes());
    bytes.extend(kind.to_le_bytes());
    bytes.extend([0u8; 8]);
    bytes.extend(children);
    bytes
}

/// Builds a plugin header around top-level children.
fn header(children: &[u8]) -> Vec<u8> {
    let mut hedr = Vec::new();
    hedr.extend(1.34f32.to_le_bytes());
    hedr.extend(0u32.to_le_bytes());
    hedr.extend(0u32.to_le_bytes());

    let mut bytes = record(*b"TES4", 0, &sub(*b"HEDR", &hedr));
    bytes.extend(children);
    bytes
}

/// Builds the 12-byte exterior grid payload.
fn grid(x: i32, y: i32) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend(x.to_le_bytes());
    bytes.extend(y.to_le_bytes());
    bytes.extend(0u32.to_le_bytes());
    bytes
}

/// Packs a four-byte signature as a group label.
fn label(signature: [u8; 4]) -> u32 {
    u32::from_le_bytes(signature)
}

/// Packs an exterior grid label. The bytes are Y then X.
fn grid_label(x: i8, y: i8) -> u32 {
    u32::from_le_bytes([y as u8, x as u8, 0, 0])
}
