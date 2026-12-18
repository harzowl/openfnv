//! World state tests with synthetic forms.

use openfnv_core::{FormId, Radians};
use openfnv_data::{
    Cell as CellData, CellGrid, LandTexture, Landscape, Named, Position, RecordKind,
    Reference as ReferenceData, Rotation, Static, StaticCollection, TextureSet, Transform,
    Worldspace,
};
use openfnv_formats_esm::Signature;

use crate::{CellHandle, FormHandle, ReferenceHandle, World, WorldError};

mod cells;
mod image_space;
mod index;
mod items;
mod references;
mod region;
mod weather;
mod weather_state;

fn id(raw: u32) -> FormId {
    FormId::from_raw(raw)
}

fn named(editor_id: &str) -> Named {
    Named {
        editor_id: Some(editor_id.to_string()),
        name: None,
        flags: 0,
    }
}

fn static_value() -> Static {
    Static {
        editor_id: Some("Rock".to_string()),
        model: Some("meshes\\rocks\\rock.nif".to_string()),
    }
}

fn cell_value(x: i32, y: i32) -> CellData {
    CellData {
        named: named("Cell"),
        grid: Some(CellGrid { x, y }),
        ..CellData::default()
    }
}

fn reference_value(base: FormId) -> ReferenceData {
    ReferenceData {
        editor_id: Some("RockRef".to_string()),
        base,
        transform: Transform::new(
            Position {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
            Rotation::new(Radians::new(0.0), Radians::new(90.0), Radians::new(0.0)),
        ),
        scale: 1.0,
        initially_disabled: false,
        enable_parent: None,
        teleport: None,
        special_render_flags: 0,
    }
}

fn add(world: &mut World, raw: u32, kind: RecordKind) -> FormHandle {
    world.add_form(id(raw), kind, 0).expect("form")
}

fn world_with_worldspace_cell(x: i32, y: i32) -> (World, FormHandle, CellHandle) {
    let mut world = World::new();
    let space = add(&mut world, 0x800, RecordKind::Worldspace);
    world
        .set_worldspace(
            space,
            Worldspace {
                named: Named::default(),
                ..Worldspace::default()
            },
        )
        .expect("worldspace");

    let cell_form = add(&mut world, 0x900, RecordKind::Cell);
    let cell = world
        .add_cell(cell_form, cell_value(x, y), Some(space))
        .expect("cell");

    (world, space, cell)
}

fn world_with_cell() -> (World, FormHandle, FormHandle, CellHandle) {
    let mut world = World::new();
    let stat = add(&mut world, 0x800, RecordKind::Static);
    let cell_form = add(&mut world, 0x900, RecordKind::Cell);
    let cell = world
        .add_cell(cell_form, cell_value(1, 2), None)
        .expect("cell");

    (world, stat, cell_form, cell)
}

struct Scene {
    world: World,
    stat: FormHandle,
    cell_form: FormHandle,
    cell: CellHandle,
    reference: ReferenceHandle,
    reference_form: FormHandle,
}

fn assert_moved(world: &World, from: CellHandle, to: CellHandle, reference: ReferenceHandle) {
    assert!(world.cell(from).expect("from").references().is_empty());
    assert_eq!(world.cell(to).expect("to").references(), [reference]);
    assert_eq!(world.reference(reference).expect("reference").cell(), to);
}

fn add_second_cell(world: &mut World) -> CellHandle {
    let cell_form = add(world, 0x901, RecordKind::Cell);

    world
        .add_cell(cell_form, cell_value(3, 4), None)
        .expect("second")
}

fn scene() -> Scene {
    let (mut world, stat, cell_form, cell) = world_with_cell();
    let reference_form = add(&mut world, 0xa00, RecordKind::Reference);
    let reference = world
        .place_reference(reference_form, stat, cell, reference_value(id(0x800)))
        .expect("reference");

    Scene {
        world,
        stat,
        cell_form,
        cell,
        reference,
        reference_form,
    }
}

#[test]
fn adds_components_and_finds_forms() {
    let mut world = World::new();
    let stat = add(&mut world, 0x800, RecordKind::Static);
    world.set_static(stat, static_value()).expect("static");

    assert_eq!(world.form(id(0x800)), Some(stat));
    assert_eq!(
        world.static_data(stat).map(|value| value.model.as_deref()),
        Some(Some("meshes\\rocks\\rock.nif"))
    );
    assert_eq!(world.forms().count(), 1);
}

#[test]
fn places_references_in_order() {
    let (mut world, stat, _, cell) = world_with_cell();
    let first_form = add(&mut world, 0xa00, RecordKind::Reference);
    let second_form = add(&mut world, 0xa01, RecordKind::Reference);
    let first = world
        .place_reference(first_form, stat, cell, reference_value(id(0x800)))
        .expect("first");
    let second = world
        .place_reference(second_form, stat, cell, reference_value(id(0x800)))
        .expect("second");

    assert_eq!(
        world.cell(cell).expect("cell").references(),
        [first, second]
    );
    assert_eq!(world.reference(first).expect("reference").base(), stat);
    assert_eq!(world.reference(first).expect("reference").cell(), cell);
    assert_eq!(world.reference(first).expect("reference").data().scale, 1.0);
}

#[test]
fn moves_a_reference_between_cells() {
    let (mut world, stat, _, first) = world_with_cell();
    let second = add_second_cell(&mut world);
    let reference_form = add(&mut world, 0xa00, RecordKind::Reference);
    let reference = world
        .place_reference(reference_form, stat, first, reference_value(id(0x800)))
        .expect("reference");

    world.move_reference(reference, second).expect("move");

    assert_moved(&world, first, second, reference);
}

#[test]
fn removes_a_reference_and_its_form() {
    let Scene {
        mut world,
        cell,
        reference,
        reference_form,
        ..
    } = scene();

    let removed = world.remove_reference(reference).expect("removed");

    assert_eq!(removed.form(), reference_form);
    assert!(world.reference(reference).is_none());
    assert!(world.form(id(0xa00)).is_none());
    assert!(world.cell(cell).expect("cell").references().is_empty());
    assert!(world.remove_reference(reference).is_none());
}

#[test]
fn removes_a_cell_and_cascades_to_references() {
    let Scene {
        mut world,
        cell_form,
        cell,
        reference,
        ..
    } = scene();

    let removed = world.remove_cell(cell).expect("cell");

    assert_eq!(removed.form(), cell_form);
    assert!(world.cell(cell).is_none());
    assert!(world.reference(reference).is_none());
    assert!(world.form(id(0x900)).is_none());
    assert!(world.form(id(0xa00)).is_none());
}

#[test]
fn rejects_duplicate_forms_and_wrong_kinds() {
    let (mut world, stat, cell_form, _) = world_with_cell();

    assert!(matches!(
        world.add_form(id(0x800), RecordKind::Static, 0),
        Err(WorldError::DuplicateForm { .. })
    ));
    assert!(matches!(
        world.set_static(cell_form, static_value()),
        Err(WorldError::WrongKind { .. })
    ));
    assert!(matches!(
        world.set_worldspace(
            stat,
            Worldspace {
                named: named("World"),
                ..Worldspace::default()
            }
        ),
        Err(WorldError::WrongKind { .. })
    ));
}

#[test]
fn rejects_a_base_mismatch() {
    let (mut world, stat, _, cell) = world_with_cell();
    let reference_form = add(&mut world, 0xa00, RecordKind::Reference);

    assert!(matches!(
        world.place_reference(reference_form, stat, cell, reference_value(id(0x801))),
        Err(WorldError::BaseMismatch { .. })
    ));
}

#[test]
fn rejects_stale_handles() {
    let Scene {
        mut world,
        stat,
        cell,
        reference,
        ..
    } = scene();

    world.remove_cell(cell).expect("cell");

    assert!(matches!(
        world.move_reference(reference, cell),
        Err(WorldError::StaleReference)
    ));
    assert!(world.form_data(stat).is_some());
}

#[test]
fn upserts_a_cell_and_keeps_references() {
    let Scene {
        mut world,
        cell_form,
        cell,
        reference,
        ..
    } = scene();

    let updated = world
        .upsert_cell(cell_form, cell_value(9, 9), None)
        .expect("upsert");
    let value = world.cell(updated).expect("cell");

    assert_eq!(updated, cell);
    assert_eq!(value.grid(), Some(CellGrid { x: 9, y: 9 }));
    assert_eq!(value.references(), [reference]);
}

#[test]
fn replaces_a_reference_in_place() {
    let Scene {
        mut world,
        stat,
        cell,
        reference,
        reference_form,
        ..
    } = scene();
    let second = add_second_cell(&mut world);
    let mut data = reference_value(id(0x800));
    data.transform.position.x = 9.0;

    let replaced = world
        .place_reference(reference_form, stat, second, data)
        .expect("replace");

    assert_eq!(replaced, reference);
    assert_moved(&world, cell, second, reference);
    assert_eq!(
        world
            .reference(reference)
            .expect("reference")
            .data()
            .transform
            .position
            .x,
        9.0
    );
}

#[test]
fn indexes_references_by_form() {
    let Scene {
        world,
        reference,
        reference_form,
        ..
    } = scene();

    assert_eq!(world.reference_by_form(reference_form), Some(reference));
}

#[test]
fn indexes_cells_by_form_and_id() {
    let (world, _, cell_form, cell) = world_with_cell();

    assert_eq!(world.cell_by_form(cell_form), Some(cell));
    assert_eq!(world.cell_by_id(id(0x900)), Some(cell));
    assert_eq!(world.cell_by_id(id(0x901)), None);
}

#[test]
fn rejects_duplicate_cells() {
    let (mut world, _, cell_form, _) = world_with_cell();

    assert!(matches!(
        world.add_cell(cell_form, cell_value(3, 4), None),
        Err(WorldError::DuplicateCell { .. })
    ));
}

#[test]
fn attaches_a_cell_to_a_worldspace() {
    let (world, worldspace, cell) = world_with_worldspace_cell(1, 2);

    assert_eq!(
        world.cell(cell).expect("cell").worldspace(),
        Some(worldspace)
    );
}

fn landscape_value() -> Landscape {
    let mut payload = Vec::new();
    payload.extend_from_slice(&100.0f32.to_le_bytes());
    payload.extend_from_slice(&[0u8; 1089]);
    payload.extend_from_slice(&[0, 0, 0]);

    Landscape::decode([(Signature::new(*b"VHGT"), payload.as_slice())]).expect("landscape")
}

#[test]
fn stores_a_cell_landscape() {
    let (mut world, _, _, cell) = world_with_cell();

    world
        .set_landscape(cell, landscape_value())
        .expect("landscape");

    let landscape = world.landscape(cell).expect("stored");
    let heights = landscape.heights.as_ref().expect("heights");

    assert_eq!(heights.height(0, 0), Some(800.0));
    assert_eq!(heights.height(32, 32), Some(800.0));
}

#[test]
fn rejects_a_landscape_for_a_removed_cell() {
    let (mut world, _, _, cell) = world_with_cell();

    world.remove_cell(cell);

    assert!(world.landscape(cell).is_none());
    assert!(matches!(
        world.set_landscape(cell, landscape_value()),
        Err(WorldError::StaleCell)
    ));
}

#[test]
fn stores_landscape_textures_and_texture_sets() {
    let mut world = World::new();
    let ltex = add(&mut world, 0x1000, RecordKind::LandTexture);
    let txst = add(&mut world, 0x1001, RecordKind::TextureSet);

    world
        .set_land_texture(
            ltex,
            LandTexture {
                editor_id: Some("LAsphalt".to_string()),
                texture_set: Some(id(0x1001)),
            },
        )
        .expect("ltex");
    world
        .set_texture_set(
            txst,
            TextureSet {
                editor_id: Some("Asphalt".to_string()),
                diffuse: Some("Landscape\\Asphalt.dds".to_string()),
                normal: None,
            },
        )
        .expect("txst");

    assert_eq!(
        world.land_texture(ltex).and_then(|value| value.texture_set),
        Some(id(0x1001))
    );
    assert_eq!(
        world
            .texture_set(txst)
            .and_then(|value| value.diffuse.as_deref()),
        Some("Landscape\\Asphalt.dds")
    );
}

mod spawn;

#[test]
fn stores_static_collections() {
    let mut world = World::new();
    let form = add(&mut world, 0xa40, RecordKind::StaticCollection);
    let collection = StaticCollection {
        editor_id: Some("Fence".to_string()),
        parts: Vec::new(),
    };

    world
        .set_static_collection(form, collection.clone())
        .expect("collection");

    assert_eq!(world.static_collection_data(form), Some(&collection));
}
