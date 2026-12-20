//! Synthetic placement tests for model-bearing references.

use openfnv_core::{FormId, Position};
use openfnv_data::{
    Cell as CellData, Furniture, Item, ItemKind, Named, RecordKind, Reference as ReferenceData,
    Rotation, Static, Transform,
};
use openfnv_world::{CellHandle, FormHandle, ReferenceHandle, World};

use super::{ActorPartKind, is_debug_model, is_visible_world_model, reference_placements};
use crate::actor_mesh_visible;

/// Adds one synthetic form with the supplied raw ID and kind.
fn add(world: &mut World, raw: u32, kind: RecordKind) -> FormHandle {
    world
        .add_form(FormId::from_raw(raw), kind, 0)
        .expect("form")
}

/// Builds a world with one base form and one interior cell.
fn scene(kind: RecordKind) -> (World, FormHandle, CellHandle) {
    let mut world = World::new();
    let base = add(&mut world, 0x800, kind);
    let cell_form = add(&mut world, 0x900, RecordKind::Cell);
    let cell = world
        .add_cell(
            cell_form,
            CellData {
                named: Named::default(),
                ..CellData::default()
            },
            None,
        )
        .expect("cell");

    (world, base, cell)
}

/// Places one reference to the base form in the supplied cell.
fn place(world: &mut World, base: FormHandle, cell: CellHandle, raw: u32) -> ReferenceHandle {
    let reference_form = add(world, raw, RecordKind::Reference);
    let base_id = world.form_data(base).expect("base form").id();

    world
        .place_reference(
            reference_form,
            base,
            cell,
            ReferenceData {
                base: base_id,
                transform: Transform::new(Position::new(1.0, 2.0, 3.0), Rotation::default()),
                scale: 1.0,
                ..ReferenceData::default()
            },
        )
        .expect("reference")
}

/// Returns the model paths placed for one reference.
fn placed_models(world: &World, reference: ReferenceHandle) -> Vec<String> {
    let mut placements = Vec::new();
    let reference = world.reference(reference).expect("reference");
    reference_placements(world, reference, &mut placements);

    placements.into_iter().map(|value| value.model).collect()
}

#[test]
fn skips_marker_models_and_keeps_visible_models() {
    assert!(is_debug_model("MarkerXHeading.nif"));
    assert!(is_debug_model("marker_audio.NIF"));
    assert!(is_debug_model("Markers\\furnituremarker01.nif"));
    assert!(!is_debug_model("Architecture\\Goodsprings\\House.NIF"));
    assert!(!is_debug_model(
        "Effects\\Ambient\\Industrial\\IndFXLightRays01.NIF"
    ));
    assert!(is_visible_world_model("Trees\\WhiteOak01.spt"));
    assert!(!is_visible_world_model("MarkerXHeading.nif"));
}

#[test]
fn places_activator_and_other_static_model_object_kinds() {
    for kind in [
        RecordKind::Activator,
        RecordKind::TalkingActivator,
        RecordKind::Terminal,
        RecordKind::PlaceableWater,
        RecordKind::Door,
        RecordKind::Static,
    ] {
        let (mut world, base, cell) = scene(kind);
        world
            .set_static(
                base,
                Static {
                    model: Some("Architecture\\Object.nif".to_string()),
                    ..Static::default()
                },
            )
            .expect("static model");

        let reference = place(&mut world, base, cell, 0xa00);

        assert_eq!(
            placed_models(&world, reference),
            ["Architecture\\Object.nif"],
            "{kind:?}"
        );
    }
}

#[test]
fn places_furniture_and_item_models() {
    let (mut world, base, cell) = scene(RecordKind::Furniture);
    world
        .set_furniture(
            base,
            Furniture {
                model: Some("Furniture\\Chair.nif".to_string()),
                ..Furniture::default()
            },
        )
        .expect("furniture model");

    let reference = place(&mut world, base, cell, 0xa00);

    assert_eq!(placed_models(&world, reference), ["Furniture\\Chair.nif"]);

    let (mut world, base, cell) = scene(RecordKind::Item);
    world
        .set_item(
            base,
            Item {
                kind: ItemKind::Miscellaneous,
                biped_model: Some("Clutter\\Book.nif".to_string()),
                ..Item::default()
            },
        )
        .expect("item model");

    let reference = place(&mut world, base, cell, 0xa01);

    assert_eq!(placed_models(&world, reference), ["Clutter\\Book.nif"]);
}

#[test]
fn places_speed_tree_records() {
    let (mut world, base, cell) = scene(RecordKind::Tree);
    world
        .set_static(
            base,
            Static {
                model: Some("Trees\\WhiteOak01.spt".to_string()),
                ..Static::default()
            },
        )
        .expect("tree model");

    let reference = place(&mut world, base, cell, 0xa00);

    assert_eq!(placed_models(&world, reference), ["Trees\\WhiteOak01.spt"]);
}

#[test]
fn hides_dismemberment_caps_and_selects_complementary_hair_variants() {
    for name in [
        "MeatCapBody:0",
        "MeatCapLimbs:0",
        "MeatCapNeckHead:0",
        "bodycaps",
        "limbcaps",
        "meathead01",
        "meatneck01",
    ] {
        assert!(!actor_mesh_visible(ActorPartKind::Body, Some(name), false));
        assert!(!actor_mesh_visible(
            ActorPartKind::Equipment,
            Some(name),
            false
        ));
    }

    assert!(actor_mesh_visible(
        ActorPartKind::Head,
        Some("HeadMale"),
        false
    ));
    assert!(actor_mesh_visible(
        ActorPartKind::Hair,
        Some("NoHat"),
        false
    ));
    assert!(!actor_mesh_visible(ActorPartKind::Hair, Some("Hat"), false));
    assert!(!actor_mesh_visible(
        ActorPartKind::Hair,
        Some("NoHat"),
        true
    ));
    assert!(actor_mesh_visible(ActorPartKind::Hair, Some("Hat"), true));
}
